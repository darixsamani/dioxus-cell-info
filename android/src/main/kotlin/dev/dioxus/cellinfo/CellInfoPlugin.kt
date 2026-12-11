package dev.dioxus.cellinfo

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.location.Location
import android.location.LocationListener
import android.location.LocationManager
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.telephony.CellInfo
import android.telephony.SubscriptionManager
import android.telephony.TelephonyManager
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.concurrent.Executors

/**
 * Kotlin side of `dioxus-cell-info`.
 *
 * Rust builds one instance with the current Activity (through the Activity's
 * class loader, see `android_bridge.rs`) and calls the `...FromRust` methods
 * below by name over JNI. Each returns a JSON string; failures are reported as
 * `{"error": "..."}` so that Rust turns them into `Error::Native`.
 *
 * Nothing here blocks for long: cell refreshes are requested asynchronously
 * (Android 10+) and the freshest result is returned by the next call.
 */
class CellInfoPlugin(private val activity: Activity) {

    companion object {
        private const val REQUEST_CODE = 7411
        private const val PREFS = "dioxus_cell_info"
        private const val KEY_CACHE = "cells_info_response"
        private const val FRESH_MS = 3000L
    }

    private val telephony = activity.getSystemService(Context.TELEPHONY_SERVICE) as? TelephonyManager
    private val subscriptions =
        activity.getSystemService(Context.TELEPHONY_SUBSCRIPTION_SERVICE) as? SubscriptionManager
    private val locationManager = activity.getSystemService(Context.LOCATION_SERVICE) as? LocationManager
    private val prefs = activity.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
    private val executor = Executors.newSingleThreadExecutor()

    private class Fresh(val at: Long, val cells: List<CellInfo>)

    private val fresh = HashMap<Int, Fresh>()

    // ------------------------------------------------------------ permissions

    private fun has(permission: String) =
        activity.checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED

    fun checkPermissionsFromRust(): String = JSONObject()
        .put("fineLocation", has(Manifest.permission.ACCESS_FINE_LOCATION))
        .put("coarseLocation", has(Manifest.permission.ACCESS_COARSE_LOCATION))
        .put("phoneState", has(Manifest.permission.READ_PHONE_STATE))
        .toString()

    /** Shows the system dialog. The answer is read back with [checkPermissionsFromRust]. */
    fun requestPermissionsFromRust() {
        activity.runOnUiThread {
            val missing = arrayOf(
                Manifest.permission.ACCESS_FINE_LOCATION,
                Manifest.permission.ACCESS_COARSE_LOCATION,
                Manifest.permission.READ_PHONE_STATE,
            ).filter { !has(it) }
            if (missing.isNotEmpty()) activity.requestPermissions(missing.toTypedArray(), REQUEST_CODE)
        }
    }

    // -------------------------------------------------------------- helpers

    private fun errorJson(message: String?): String =
        "{\"error\":" + JSONObject.quote(message ?: "unknown error") + "}"

    private inline fun guarded(block: () -> String): String = try {
        block()
    } catch (e: SecurityException) {
        errorJson("permission denied: " + e.message)
    } catch (e: Throwable) {
        errorJson(e.javaClass.simpleName + ": " + e.message)
    }

    private data class Sub(val id: Int?, val manager: TelephonyManager)

    /** Active subscriptions, default data SIM first; the default manager when there is none. */
    @SuppressLint("MissingPermission")
    private fun managers(): List<Sub> {
        val base = telephony ?: return emptyList()
        val infos = try {
            subscriptions?.activeSubscriptionInfoList
        } catch (e: SecurityException) {
            null
        }
        if (infos.isNullOrEmpty()) return listOf(Sub(null, base))
        val defaultData = SubscriptionManager.getDefaultDataSubscriptionId()
        return infos.map { Sub(it.subscriptionId, base.createForSubscriptionId(it.subscriptionId)) }
            .sortedBy { if (it.id == defaultData) 0 else 1 }
    }

    private fun defaultDataManager(): TelephonyManager? {
        val base = telephony ?: return null
        val id = SubscriptionManager.getDefaultDataSubscriptionId()
        return if (id == SubscriptionManager.INVALID_SUBSCRIPTION_ID) base else base.createForSubscriptionId(id)
    }

    // ----------------------------------------------------------------- cells

    @SuppressLint("MissingPermission")
    private fun requestRefresh(sub: Sub) {
        if (Build.VERSION.SDK_INT < 29) return
        try {
            sub.manager.requestCellInfoUpdate(executor, object : TelephonyManager.CellInfoCallback() {
                override fun onCellInfo(cellInfo: MutableList<CellInfo>) {
                    synchronized(fresh) { fresh[sub.id ?: -1] = Fresh(System.currentTimeMillis(), cellInfo) }
                }

                override fun onError(errorCode: Int, detail: Throwable?) {}
            })
        } catch (e: Exception) {
            // Throttled or not permitted: the cached allCellInfo below is still returned.
        }
    }

    @SuppressLint("MissingPermission")
    private fun collectCells(): JSONObject {
        val now = System.currentTimeMillis()
        val primary = JSONArray()
        val secondary = JSONArray()
        val neighbors = JSONArray()
        val seen = HashSet<String>()
        for (sub in managers()) {
            requestRefresh(sub)
            val cached = synchronized(fresh) { fresh[sub.id ?: -1] }
            val cells: List<CellInfo> =
                if (cached != null && now - cached.at < FRESH_MS) cached.cells
                else sub.manager.allCellInfo ?: emptyList()
            val iso = sub.manager.networkCountryIso?.takeIf { it.isNotEmpty() }
            val homeMcc = sub.manager.networkOperator?.takeIf { it.length >= 5 }?.substring(0, 3)
            for (info in cells) {
                val parsed = CellParser.parse(info, sub.id, iso, homeMcc) ?: continue
                if (!seen.add(parsed.key)) continue
                when (parsed.status) {
                    "PRIMARY" -> primary.put(parsed.json)
                    "SECONDARY" -> secondary.put(parsed.json)
                    else -> neighbors.put(parsed.json)
                }
            }
        }
        return JSONObject()
            .put("timestamp", now)
            .put("primaryCellList", primary)
            .put("secondaryCellList", secondary)
            .put("neighboringCellList", neighbors)
    }

    fun getCellInfoFromRust(): String = guarded {
        val json = collectCells().toString()
        prefs.edit().putString(KEY_CACHE, json).apply()
        json
    }

    /** Last response stored by [getCellInfoFromRust] (`sharedPreference` in the Flutter plugin). */
    fun getCachedCellInfoFromRust(): String? = prefs.getString(KEY_CACHE, null)

    // ------------------------------------------------------------------ SIMs

    @SuppressLint("MissingPermission")
    private fun simList(): JSONArray {
        val out = JSONArray()
        val infos = try {
            subscriptions?.activeSubscriptionInfoList
        } catch (e: SecurityException) {
            null
        } ?: return out
        for (si in infos) {
            val mcc = if (Build.VERSION.SDK_INT >= 29) si.mccString else si.mcc.takeIf { it != 0 }?.toString()
            val mnc = if (Build.VERSION.SDK_INT >= 29) si.mncString
            else si.mnc.takeIf { it != 0 }?.let { String.format("%02d", it) }
            val number = try {
                @Suppress("DEPRECATION") si.number?.takeIf { it.isNotEmpty() }
            } catch (e: Exception) {
                null
            }
            out.put(
                JSONObject()
                    .putOpt("carrierName", si.carrierName?.toString())
                    .putOpt("displayName", si.displayName?.toString())
                    .putOpt("mcc", mcc)
                    .putOpt("mnc", mnc)
                    .putOpt("subscriptionInfoNumber", number)
                    .put("simSlotIndex", si.simSlotIndex)
                    .put("subscriptionId", si.subscriptionId)
                    .putOpt("countryIso", si.countryIso)
            )
        }
        return out
    }

    fun getSimInfoFromRust(): String = guarded {
        JSONObject().put("simInfoList", simList()).toString()
    }

    // --------------------------------------------------------------- service

    private fun networkTypeName(type: Int): String = when (type) {
        TelephonyManager.NETWORK_TYPE_GPRS -> "GPRS"
        TelephonyManager.NETWORK_TYPE_EDGE -> "EDGE"
        TelephonyManager.NETWORK_TYPE_UMTS -> "UMTS"
        TelephonyManager.NETWORK_TYPE_CDMA -> "CDMA"
        TelephonyManager.NETWORK_TYPE_EVDO_0 -> "EVDO_0"
        TelephonyManager.NETWORK_TYPE_EVDO_A -> "EVDO_A"
        TelephonyManager.NETWORK_TYPE_1xRTT -> "1xRTT"
        TelephonyManager.NETWORK_TYPE_HSDPA -> "HSDPA"
        TelephonyManager.NETWORK_TYPE_HSUPA -> "HSUPA"
        TelephonyManager.NETWORK_TYPE_HSPA -> "HSPA"
        TelephonyManager.NETWORK_TYPE_IDEN -> "IDEN"
        TelephonyManager.NETWORK_TYPE_EVDO_B -> "EVDO_B"
        TelephonyManager.NETWORK_TYPE_LTE -> "LTE"
        TelephonyManager.NETWORK_TYPE_EHRPD -> "EHRPD"
        TelephonyManager.NETWORK_TYPE_HSPAP -> "HSPAP"
        TelephonyManager.NETWORK_TYPE_GSM -> "GSM"
        TelephonyManager.NETWORK_TYPE_TD_SCDMA -> "TD_SCDMA"
        TelephonyManager.NETWORK_TYPE_IWLAN -> "IWLAN"
        19 -> "LTE_CA"
        20 -> "NR"
        else -> "UNKNOWN"
    }

    @SuppressLint("MissingPermission")
    private fun serviceJson(): JSONObject {
        val tm = defaultDataManager() ?: return JSONObject()
        val o = JSONObject()
        o.putOpt("operatorName", tm.networkOperatorName?.takeIf { it.isNotEmpty() })
        o.putOpt("operatorNumeric", tm.networkOperator?.takeIf { it.isNotEmpty() })
        o.putOpt("simOperatorName", tm.simOperatorName?.takeIf { it.isNotEmpty() })
        o.put("isRoaming", tm.isNetworkRoaming)
        try {
            o.put("dataNetworkType", networkTypeName(tm.dataNetworkType))
            o.put("voiceNetworkType", networkTypeName(tm.voiceNetworkType))
        } catch (e: SecurityException) {
        }
        try {
            val state = tm.serviceState
            if (state != null) {
                if (Build.VERSION.SDK_INT >= 28) {
                    val bw = state.cellBandwidths
                    o.put("cellBandwidths", JSONArray(bw.toList()))
                    o.put("carrierAggregation", bw.size > 1)
                }
                if (Build.VERSION.SDK_INT >= 30) {
                    Regex("nrState=(\\w+)").find(state.toString())?.let { o.put("nrState", it.groupValues[1]) }
                }
            }
        } catch (e: Exception) {
        }
        return o
    }

    fun getServiceInfoFromRust(): String = guarded { serviceJson().toString() }

    // ---------------------------------------------------------------- device

    fun getDeviceInfoFromRust(): String = JSONObject()
        .put("manufacturer", Build.MANUFACTURER)
        .put("brand", Build.BRAND)
        .put("model", Build.MODEL)
        .put("device", Build.DEVICE)
        .put("product", Build.PRODUCT)
        .put("hardware", Build.HARDWARE)
        .put("release", Build.VERSION.RELEASE)
        .put("sdkInt", Build.VERSION.SDK_INT)
        .put("display", Build.DISPLAY)
        .toString()

    // -------------------------------------------------------------- location

    @Volatile
    private var lastLocation: Location? = null
    private var listener: LocationListener? = null

    private fun consider(loc: Location) {
        val last = lastLocation
        val gps = LocationManager.GPS_PROVIDER
        if (last == null || loc.provider == gps || last.provider != gps || loc.time - last.time > 15000) {
            lastLocation = loc
        }
    }

    private fun stopLocationInternal() {
        listener?.let { l -> try { locationManager?.removeUpdates(l) } catch (e: Exception) {} }
        listener = null
    }

    @SuppressLint("MissingPermission")
    fun startLocationUpdatesFromRust(optionsJson: String) {
        val opts = try { JSONObject(optionsJson) } catch (e: Exception) { JSONObject() }
        val minTime = opts.optLong("minTimeMs", 1000L)
        val minDistance = opts.optDouble("minDistanceM", 0.0).toFloat()
        Handler(Looper.getMainLooper()).post {
            stopLocationInternal()
            val lm = locationManager ?: return@post
            if (!has(Manifest.permission.ACCESS_FINE_LOCATION) && !has(Manifest.permission.ACCESS_COARSE_LOCATION)) {
                return@post
            }
            val l = object : LocationListener {
                override fun onLocationChanged(location: Location) = consider(location)
                @Deprecated("Deprecated in Java")
                override fun onStatusChanged(provider: String?, status: Int, extras: Bundle?) {}
                override fun onProviderEnabled(provider: String) {}
                override fun onProviderDisabled(provider: String) {}
            }
            listener = l
            for (p in listOf(LocationManager.GPS_PROVIDER, LocationManager.NETWORK_PROVIDER)) {
                try {
                    if (lm.isProviderEnabled(p)) lm.requestLocationUpdates(p, minTime, minDistance, l, Looper.getMainLooper())
                } catch (e: Exception) {
                }
            }
        }
    }

    fun stopLocationUpdatesFromRust() {
        Handler(Looper.getMainLooper()).post { stopLocationInternal() }
    }

    @SuppressLint("MissingPermission")
    private fun currentLocation(): Location? {
        lastLocation?.let { return it }
        val lm = locationManager ?: return null
        return try {
            listOf(LocationManager.GPS_PROVIDER, LocationManager.NETWORK_PROVIDER)
                .mapNotNull { lm.getLastKnownLocation(it) }
                .maxByOrNull { it.time }
        } catch (e: SecurityException) {
            null
        }
    }

    private fun locationJson(loc: Location): JSONObject = JSONObject()
        .put("latitude", loc.latitude)
        .put("longitude", loc.longitude)
        .put("timestamp", loc.time)
        .putOpt("provider", loc.provider)
        .apply {
            if (loc.hasAltitude()) put("altitude", loc.altitude)
            if (loc.hasAccuracy()) put("accuracy", loc.accuracy.toDouble())
            if (loc.hasSpeed()) put("speed", loc.speed.toDouble())
            if (loc.hasBearing()) put("bearing", loc.bearing.toDouble())
        }

    /** Latest fix as JSON, or null when there is none yet. */
    fun getLocationFromRust(): String? = currentLocation()?.let { locationJson(it).toString() }

    // -------------------------------------------------------------- snapshot

    fun getSnapshotFromRust(): String = guarded {
        val o = JSONObject()
            .put("timestamp", System.currentTimeMillis())
            .put("cells", collectCells())
            .put("sims", simList())
            .put("service", serviceJson())
        currentLocation()?.let { o.put("location", locationJson(it)) }
        prefs.edit().putString(KEY_CACHE, o.getJSONObject("cells").toString()).apply()
        o.toString()
    }

    // ---------------------------------------------------------------- export

    /** Writes into `<app external files>/drive-tests/`; returns the absolute path or null. */
    fun exportFileFromRust(name: String, content: String): String? = try {
        val dir = File(activity.getExternalFilesDir(null) ?: activity.filesDir, "drive-tests")
        dir.mkdirs()
        val file = File(dir, name.replace(Regex("[^A-Za-z0-9._-]"), "_"))
        file.writeText(content)
        file.absolutePath
    } catch (e: Exception) {
        null
    }

    fun shareTextFromRust(subject: String, text: String) {
        activity.runOnUiThread {
            val send = Intent(Intent.ACTION_SEND).apply {
                type = "text/plain"
                putExtra(Intent.EXTRA_SUBJECT, subject)
                putExtra(Intent.EXTRA_TEXT, text)
            }
            activity.startActivity(Intent.createChooser(send, subject))
        }
    }
}
