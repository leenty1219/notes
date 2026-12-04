---
title: "CSSM_TP_CertGroupPrune"
path: /documentation/security/cssm_tp_certgroupprune
url: https://developer.apple.com/documentation/security/cssm_tp_certgroupprune
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_TP_CertGroupPrune

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_TP_CertGroupPrune(CSSM_TP_HANDLE TPHandle, CSSM_CL_HANDLE CLHandle, const CSSM_DL_DB_LIST *DBList, const CSSM_CERTGROUP *OrderedCertGroup, CSSM_CERTGROUP_PTR*PrunedCertGroup);
```
