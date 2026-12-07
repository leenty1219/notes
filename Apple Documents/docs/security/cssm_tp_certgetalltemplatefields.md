---
title: "CSSM_TP_CertGetAllTemplateFields"
path: /documentation/security/cssm_tp_certgetalltemplatefields
url: https://developer.apple.com/documentation/security/cssm_tp_certgetalltemplatefields
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_TP_CertGetAllTemplateFields

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_TP_CertGetAllTemplateFields(CSSM_TP_HANDLE TPHandle, CSSM_CL_HANDLE CLHandle, const SecAsn1Item *CertTemplate, uint32 *NumberOfFields, CSSM_FIELD_PTR*CertFields);
```
