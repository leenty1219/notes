---
title: "CSSM_UnwrapKeyP"
path: /documentation/security/cssm_unwrapkeyp
url: https://developer.apple.com/documentation/security/cssm_unwrapkeyp
kind: func
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_UnwrapKeyP

*Function*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
CSSM_RETURN CSSM_UnwrapKeyP(CSSM_CC_HANDLE CCHandle, const CSSM_KEY *PublicKey, const CSSM_WRAP_KEY *WrappedKey, uint32 KeyUsage, uint32 KeyAttr, const SecAsn1Item *KeyLabel, const CSSM_RESOURCE_CONTROL_CONTEXT *CredAndAclEntry, CSSM_KEY_PTR UnwrappedKey, CSSM_DATA_PTR DescriptiveData, CSSM_PRIVILEGE Privilege);
```
