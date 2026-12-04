---
title: "cssm_spi_csp_funcs"
path: /documentation/security/cssm_spi_csp_funcs-c.struct
url: https://developer.apple.com/documentation/security/cssm_spi_csp_funcs-c.struct
kind: struct
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# cssm_spi_csp_funcs

*Structure*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
struct cssm_spi_csp_funcs;
```

## Topics

### Instance Properties

- [`ChangeKeyAcl`](cssm_spi_csp_funcs-c.struct/changekeyacl.md) *(deprecated)*
- [`ChangeKeyOwner`](cssm_spi_csp_funcs-c.struct/changekeyowner.md) *(deprecated)*
- [`ChangeLoginAcl`](cssm_spi_csp_funcs-c.struct/changeloginacl.md) *(deprecated)*
- [`ChangeLoginOwner`](cssm_spi_csp_funcs-c.struct/changeloginowner.md) *(deprecated)*
- [`DecryptData`](cssm_spi_csp_funcs-c.struct/decryptdata.md) *(deprecated)*
- [`DecryptDataFinal`](cssm_spi_csp_funcs-c.struct/decryptdatafinal.md) *(deprecated)*
- [`DecryptDataInit`](cssm_spi_csp_funcs-c.struct/decryptdatainit.md) *(deprecated)*
- [`DecryptDataUpdate`](cssm_spi_csp_funcs-c.struct/decryptdataupdate.md) *(deprecated)*
- [`DeriveKey`](cssm_spi_csp_funcs-c.struct/derivekey.md) *(deprecated)*
- [`DigestData`](cssm_spi_csp_funcs-c.struct/digestdata.md) *(deprecated)*
- [`DigestDataClone`](cssm_spi_csp_funcs-c.struct/digestdataclone.md) *(deprecated)*
- [`DigestDataFinal`](cssm_spi_csp_funcs-c.struct/digestdatafinal.md) *(deprecated)*
- [`DigestDataInit`](cssm_spi_csp_funcs-c.struct/digestdatainit.md) *(deprecated)*
- [`DigestDataUpdate`](cssm_spi_csp_funcs-c.struct/digestdataupdate.md) *(deprecated)*
- [`EncryptData`](cssm_spi_csp_funcs-c.struct/encryptdata.md) *(deprecated)*
- [`EncryptDataFinal`](cssm_spi_csp_funcs-c.struct/encryptdatafinal.md) *(deprecated)*
- [`EncryptDataInit`](cssm_spi_csp_funcs-c.struct/encryptdatainit.md) *(deprecated)*
- [`EncryptDataUpdate`](cssm_spi_csp_funcs-c.struct/encryptdataupdate.md) *(deprecated)*
- [`EventNotify`](cssm_spi_csp_funcs-c.struct/eventnotify.md) *(deprecated)*
- [`FreeKey`](cssm_spi_csp_funcs-c.struct/freekey.md) *(deprecated)*
- [`GenerateAlgorithmParams`](cssm_spi_csp_funcs-c.struct/generatealgorithmparams.md) *(deprecated)*
- [`GenerateKey`](cssm_spi_csp_funcs-c.struct/generatekey.md) *(deprecated)*
- [`GenerateKeyPair`](cssm_spi_csp_funcs-c.struct/generatekeypair.md) *(deprecated)*
- [`GenerateMac`](cssm_spi_csp_funcs-c.struct/generatemac.md) *(deprecated)*
- [`GenerateMacFinal`](cssm_spi_csp_funcs-c.struct/generatemacfinal.md) *(deprecated)*
- [`GenerateMacInit`](cssm_spi_csp_funcs-c.struct/generatemacinit.md) *(deprecated)*
- [`GenerateMacUpdate`](cssm_spi_csp_funcs-c.struct/generatemacupdate.md) *(deprecated)*
- [`GenerateRandom`](cssm_spi_csp_funcs-c.struct/generaterandom.md) *(deprecated)*
- [`GetKeyAcl`](cssm_spi_csp_funcs-c.struct/getkeyacl.md) *(deprecated)*
- [`GetKeyOwner`](cssm_spi_csp_funcs-c.struct/getkeyowner.md) *(deprecated)*
- [`GetLoginAcl`](cssm_spi_csp_funcs-c.struct/getloginacl.md) *(deprecated)*
- [`GetLoginOwner`](cssm_spi_csp_funcs-c.struct/getloginowner.md) *(deprecated)*
- [`GetOperationalStatistics`](cssm_spi_csp_funcs-c.struct/getoperationalstatistics.md) *(deprecated)*
- [`GetTimeValue`](cssm_spi_csp_funcs-c.struct/gettimevalue.md) *(deprecated)*
- [`Login`](cssm_spi_csp_funcs-c.struct/login.md) *(deprecated)*
- [`Logout`](cssm_spi_csp_funcs-c.struct/logout.md) *(deprecated)*
- [`ObtainPrivateKeyFromPublicKey`](cssm_spi_csp_funcs-c.struct/obtainprivatekeyfrompublickey.md) *(deprecated)*
- [`PassThrough`](cssm_spi_csp_funcs-c.struct/passthrough.md) *(deprecated)*
- [`QueryKeySizeInBits`](cssm_spi_csp_funcs-c.struct/querykeysizeinbits.md) *(deprecated)*
- [`QuerySize`](cssm_spi_csp_funcs-c.struct/querysize.md) *(deprecated)*
- [`RetrieveCounter`](cssm_spi_csp_funcs-c.struct/retrievecounter.md) *(deprecated)*
- [`RetrieveUniqueId`](cssm_spi_csp_funcs-c.struct/retrieveuniqueid.md) *(deprecated)*
- [`SignData`](cssm_spi_csp_funcs-c.struct/signdata.md) *(deprecated)*
- [`SignDataFinal`](cssm_spi_csp_funcs-c.struct/signdatafinal.md) *(deprecated)*
- [`SignDataInit`](cssm_spi_csp_funcs-c.struct/signdatainit.md) *(deprecated)*
- [`SignDataUpdate`](cssm_spi_csp_funcs-c.struct/signdataupdate.md) *(deprecated)*
- [`UnwrapKey`](cssm_spi_csp_funcs-c.struct/unwrapkey.md) *(deprecated)*
- [`VerifyData`](cssm_spi_csp_funcs-c.struct/verifydata.md) *(deprecated)*
- [`VerifyDataFinal`](cssm_spi_csp_funcs-c.struct/verifydatafinal.md) *(deprecated)*
- [`VerifyDataInit`](cssm_spi_csp_funcs-c.struct/verifydatainit.md) *(deprecated)*
- [`VerifyDataUpdate`](cssm_spi_csp_funcs-c.struct/verifydataupdate.md) *(deprecated)*
- [`VerifyDevice`](cssm_spi_csp_funcs-c.struct/verifydevice.md) *(deprecated)*
- [`VerifyMac`](cssm_spi_csp_funcs-c.struct/verifymac.md) *(deprecated)*
- [`VerifyMacFinal`](cssm_spi_csp_funcs-c.struct/verifymacfinal.md) *(deprecated)*
- [`VerifyMacInit`](cssm_spi_csp_funcs-c.struct/verifymacinit.md) *(deprecated)*
- [`VerifyMacUpdate`](cssm_spi_csp_funcs-c.struct/verifymacupdate.md) *(deprecated)*
- [`WrapKey`](cssm_spi_csp_funcs-c.struct/wrapkey.md) *(deprecated)*
