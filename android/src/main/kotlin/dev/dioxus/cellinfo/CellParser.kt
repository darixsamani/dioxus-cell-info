package dev.dioxus.cellinfo

import android.os.Build
import android.telephony.CellIdentityCdma
import android.telephony.CellIdentityGsm
import android.telephony.CellIdentityLte
import android.telephony.CellIdentityNr
import android.telephony.CellIdentityTdscdma
import android.telephony.CellIdentityWcdma
import android.telephony.CellInfo
import android.telephony.CellInfoCdma
import android.telephony.CellInfoGsm
import android.telephony.CellInfoLte
import android.telephony.CellInfoNr
import android.telephony.CellInfoTdscdma
import android.telephony.CellInfoWcdma
import android.telephony.CellSignalStrengthNr
import org.json.JSONObject

/** A parsed cell: its JSON (`{"type": "LTE", "lte": {...}}`), status and a dedupe key. */
internal class ParsedCell(val json: JSONObject, val status: String, val key: String)

/**
 * Turns `android.telephony.CellInfo` into the JSON the Rust side deserializes.
 *
 * Only raw values are emitted. Band number / name / frequency and derived ids
 * (eNB, RNC, NCC, CGI...) are computed in Rust, where they are unit-tested.
 */
internal object CellParser {

    /** `CellInfo.UNAVAILABLE` and friends -> null. */
    private fun Int.av(): Int? = if (this == Int.MAX_VALUE || this == Int.MIN_VALUE) null else this
    private fun Long.av(): Long? = if (this == Long.MAX_VALUE || this == Long.MIN_VALUE) null else this

    private fun JSONObject.opt2(name: String, value: Any?): JSONObject {
        if (value != null) put(name, value)
        return this
    }

    private fun network(mccStr: String?, mncStr: String?, mccInt: Int, mncInt: Int, iso: String?): JSONObject {
        val mcc = mccStr ?: mccInt.av()?.toString()
        val mnc = mncStr ?: mncInt.av()?.let { String.format("%02d", it) }
        return JSONObject().opt2("iso", iso).opt2("mcc", mcc).opt2("mnc", mnc)
    }

    private fun band(channel: Int?): JSONObject = JSONObject().opt2("channelNumber", channel)

    private fun status(info: CellInfo): String {
        if (Build.VERSION.SDK_INT >= 28) {
            when (info.cellConnectionStatus) {
                CellInfo.CONNECTION_PRIMARY_SERVING -> return "PRIMARY"
                CellInfo.CONNECTION_SECONDARY_SERVING -> return "SECONDARY"
                else -> {}
            }
        }
        return if (info.isRegistered) "PRIMARY" else "NONE"
    }

    /**
     * @param iso country code to attach when the cell's MCC matches the
     *            registered network (null otherwise).
     * @param homeMcc MCC of the registered network, used to decide whether [iso] applies.
     */
    fun parse(info: CellInfo, subId: Int?, iso: String?, homeMcc: String?): ParsedCell? {
        val status = status(info)
        val sub = subId?.takeIf { it >= 0 }
        fun common(o: JSONObject, net: JSONObject): JSONObject {
            val isoOk = if (net.optString("mcc") == homeMcc) iso else null
            if (isoOk != null) net.put("iso", isoOk)
            return o.put("connectionStatus", status).opt2("subscriptionId", sub).put("network", net)
        }
        return try {
            when {
                info is CellInfoLte -> lte(info, ::common, status)
                info is CellInfoGsm -> gsm(info, ::common, status)
                info is CellInfoWcdma -> wcdma(info, ::common, status)
                info is CellInfoCdma -> cdma(info, ::common, status)
                Build.VERSION.SDK_INT >= 29 && info is CellInfoNr -> nr(info, ::common, status)
                Build.VERSION.SDK_INT >= 29 && info is CellInfoTdscdma -> tdscdma(info, ::common, status)
                else -> null
            }
        } catch (e: Exception) {
            null
        }
    }

    private fun wrap(type: String, field: String, body: JSONObject, key: String, status: String) =
        ParsedCell(JSONObject().put("type", type).put(field, body), status, key)

    // ------------------------------------------------------------------ LTE
    private fun lte(info: CellInfoLte, common: (JSONObject, JSONObject) -> JSONObject, status: String): ParsedCell {
        val id: CellIdentityLte = info.cellIdentity
        val ss = info.cellSignalStrength
        val sdk = Build.VERSION.SDK_INT
        val net = network(
            if (sdk >= 28) id.mccString else null, if (sdk >= 28) id.mncString else null,
            @Suppress("DEPRECATION") id.mcc, @Suppress("DEPRECATION") id.mnc, null
        )
        val earfcn = if (sdk >= 24) id.earfcn.av() else null
        val rssi = if (sdk >= 29) ss.rssi.av() else null
        val signal = JSONObject()
            .put("dbm", ss.dbm)
            .opt2("rsrpAsu", ss.asuLevel.av())
            .opt2("rssiAsu", rssi?.let { (it + 113) / 2 })
            .opt2("rssi", rssi)
            .opt2("timingAdvance", ss.timingAdvance.av())
        if (sdk >= 26) {
            signal.opt2("rsrp", ss.rsrp.av()?.toDouble())
                .opt2("rsrq", ss.rsrq.av()?.toDouble())
                .opt2("snr", ss.rssnr.av()?.let { it / 10.0 })
                .opt2("cqi", ss.cqi.av())
        } else {
            signal.opt2("rsrp", ss.dbm.toDouble())
        }
        val body = common(JSONObject(), net)
            .put("bandLTE", band(earfcn))
            .put("signalLTE", signal)
            .opt2("bandwidth", if (sdk >= 28) id.bandwidth.av() else null)
            .opt2("eci", id.ci.av()?.toLong())
            .opt2("tac", id.tac.av())
            .opt2("pci", id.pci.av())
        val key = "LTE|${net.optString("mcc")}${net.optString("mnc")}|${id.ci}|${id.pci}|$earfcn"
        return wrap("LTE", "lte", body, key, status)
    }

    // ------------------------------------------------------------------ GSM
    private fun gsm(info: CellInfoGsm, common: (JSONObject, JSONObject) -> JSONObject, status: String): ParsedCell {
        val id: CellIdentityGsm = info.cellIdentity
        val ss = info.cellSignalStrength
        val sdk = Build.VERSION.SDK_INT
        val net = network(
            if (sdk >= 28) id.mccString else null, if (sdk >= 28) id.mncString else null,
            @Suppress("DEPRECATION") id.mcc, @Suppress("DEPRECATION") id.mnc, null
        )
        val arfcn = if (sdk >= 24) id.arfcn.av() else null
        val signal = JSONObject()
            .put("dbm", ss.dbm)
            .put("rssi", ss.dbm)
            .opt2("rssiAsu", ss.asuLevel.av())
            .opt2("timingAdvance", if (sdk >= 26) ss.timingAdvance.av() else null)
            .opt2("bitErrorRate", if (sdk >= 29) ss.bitErrorRate.av() else null)
        val body = common(JSONObject(), net)
            .put("bandGSM", band(arfcn))
            .put("signalGSM", signal)
            .opt2("cid", id.cid.av())
            .opt2("lac", id.lac.av())
            .opt2("bsic", if (sdk >= 24) id.bsic.av() else null)
            .opt2("arfcn", arfcn)
        val key = "GSM|${net.optString("mcc")}${net.optString("mnc")}|${id.lac}|${id.cid}|$arfcn"
        return wrap("GSM", "gsm", body, key, status)
    }

    // ---------------------------------------------------------------- WCDMA
    private fun wcdma(info: CellInfoWcdma, common: (JSONObject, JSONObject) -> JSONObject, status: String): ParsedCell {
        val id: CellIdentityWcdma = info.cellIdentity
        val ss = info.cellSignalStrength
        val sdk = Build.VERSION.SDK_INT
        val net = network(
            if (sdk >= 28) id.mccString else null, if (sdk >= 28) id.mncString else null,
            @Suppress("DEPRECATION") id.mcc, @Suppress("DEPRECATION") id.mnc, null
        )
        val uarfcn = if (sdk >= 24) id.uarfcn.av() else null
        // On WCDMA the platform's "dbm" is the RSCP.
        val signal = JSONObject()
            .put("dbm", ss.dbm)
            .put("rscp", ss.dbm)
            .opt2("rscpAsu", ss.asuLevel.av())
            .opt2("ecno", if (sdk >= 30) ss.ecNo.av()?.toDouble() else null)
        val body = common(JSONObject(), net)
            .put("bandWCDMA", band(uarfcn))
            .put("signalWCDMA", signal)
            .opt2("ci", id.cid.av()?.toLong())
            .opt2("lac", id.lac.av())
            .opt2("psc", id.psc.av())
        val key = "WCDMA|${net.optString("mcc")}${net.optString("mnc")}|${id.lac}|${id.cid}|${id.psc}"
        return wrap("WCDMA", "wcdma", body, key, status)
    }

    // ----------------------------------------------------------------- CDMA
    private fun cdma(info: CellInfoCdma, common: (JSONObject, JSONObject) -> JSONObject, status: String): ParsedCell {
        val id: CellIdentityCdma = info.cellIdentity
        val ss = info.cellSignalStrength
        val signal = JSONObject()
            .put("dbm", ss.dbm)
            .opt2("cdmaRssi", ss.cdmaDbm.av())
            .opt2("cdmaEcio", ss.cdmaEcio.av()?.let { it / 10.0 })
            .opt2("evdoRssi", ss.evdoDbm.av())
            .opt2("evdoEcio", ss.evdoEcio.av()?.let { it / 10.0 })
            .opt2("evdoSnr", ss.evdoSnr.av())
        val body = common(JSONObject(), JSONObject())
            .put("bandCDMA", band(null))
            .put("signalCDMA", signal)
            .opt2("sid", id.systemId.av())
            .opt2("nid", id.networkId.av())
            .opt2("bid", id.basestationId.av())
            .opt2("latitude", id.latitude.av()?.let { it / 14400.0 })
            .opt2("longitude", id.longitude.av()?.let { it / 14400.0 })
        val key = "CDMA|${id.systemId}|${id.networkId}|${id.basestationId}"
        return wrap("CDMA", "cdma", body, key, status)
    }

    // ------------------------------------------------------------------- NR
    private fun nr(info: CellInfoNr, common: (JSONObject, JSONObject) -> JSONObject, status: String): ParsedCell {
        val id = info.cellIdentity as CellIdentityNr
        val ss = info.cellSignalStrength as CellSignalStrengthNr
        val net = network(id.mccString, id.mncString, Int.MAX_VALUE, Int.MAX_VALUE, null)
        val arfcn = id.nrarfcn.av()
        val signal = JSONObject()
            .put("dbm", ss.dbm)
            .opt2("csiRsrp", ss.csiRsrp.av())
            .opt2("csiRsrq", ss.csiRsrq.av())
            .opt2("csiSinr", ss.csiSinr.av())
            .opt2("ssRsrp", ss.ssRsrp.av())
            .opt2("ssRsrq", ss.ssRsrq.av())
            .opt2("ssSinr", ss.ssSinr.av())
            .opt2("ssRsrpAsu", ss.ssRsrp.av()?.let { it + 140 })
            .opt2("csiRsrpAsu", ss.csiRsrp.av()?.let { it + 140 })
        val band = band(arfcn)
        if (Build.VERSION.SDK_INT >= 30) id.bands.firstOrNull()?.let { band.put("number", it) }
        val body = common(JSONObject(), net)
            .put("bandNR", band)
            .put("signalNR", signal)
            .opt2("nci", id.nci.av())
            .opt2("pci", id.pci.av())
            .opt2("tac", id.tac.av())
        val key = "NR|${net.optString("mcc")}${net.optString("mnc")}|${id.nci}|${id.pci}|$arfcn"
        return wrap("NR", "nr", body, key, status)
    }

    // -------------------------------------------------------------- TD-SCDMA
    private fun tdscdma(info: CellInfoTdscdma, common: (JSONObject, JSONObject) -> JSONObject, status: String): ParsedCell {
        val id: CellIdentityTdscdma = info.cellIdentity
        val ss = info.cellSignalStrength
        val net = network(id.mccString, id.mncString, Int.MAX_VALUE, Int.MAX_VALUE, null)
        val signal = JSONObject()
            .put("dbm", ss.dbm)
            .put("rscp", ss.dbm)
            .opt2("rscpAsu", ss.asuLevel.av())
        val body = common(JSONObject(), net)
            .put("bandTDSCDMA", band(id.uarfcn.av()))
            .put("signalTDSCDMA", signal)
            .opt2("lac", id.lac.av())
            .opt2("cid", id.cid.av())
            .opt2("cpid", id.cpid.av())
        val key = "TDSCDMA|${net.optString("mcc")}${net.optString("mnc")}|${id.lac}|${id.cid}|${id.cpid}"
        return wrap("TDSCDMA", "tdscdma", body, key, status)
    }
}
