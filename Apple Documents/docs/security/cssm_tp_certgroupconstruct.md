---
title: "CSSM_TP_CertGroupConstruct"
path: /documentation/security/cssm_tp_certgroupconstruct
url: https://developer.apple.com/documentation/security/cssm_tp_certgroupconstruct
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_TP_CertGroupConstruct

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_TP_CertGroupConstruct(CSSM_TP_HANDLE TPHandle, CSSM_CL_HANDLE CLHandle, CSSM_CSP_HANDLE CSPHandle, const CSSM_DL_DB_LIST *DBList, const void *ConstructParams, const CSSM_CERTGROUP *CertGroupFrag, CSSM_CERTGROUP_PTR*CertGroup);
```
