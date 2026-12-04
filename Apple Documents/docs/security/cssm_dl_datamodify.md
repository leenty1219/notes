---
title: "CSSM_DL_DataModify"
path: /documentation/security/cssm_dl_datamodify
url: https://developer.apple.com/documentation/security/cssm_dl_datamodify
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_DL_DataModify

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_DL_DataModify(CSSM_DL_DB_HANDLE DLDBHandle, CSSM_DB_RECORDTYPE RecordType, CSSM_DB_UNIQUE_RECORD_PTR UniqueRecordIdentifier, const CSSM_DB_RECORD_ATTRIBUTE_DATA *AttributesToBeModified, const SecAsn1Item *DataToBeModified, CSSM_DB_MODIFY_MODE ModifyMode);
```
