---
title: "CSSM_CHALLENGE_CALLBACK"
path: /documentation/security/cssm_challenge_callback
url: https://developer.apple.com/documentation/security/cssm_challenge_callback
kind: typealias
module: Security
platforms: "macOS 10.0+ (deprecated 10.7)"
---

# CSSM_CHALLENGE_CALLBACK

*Type Alias*

**Availability:** macOS 10.0+ (deprecated 10.7)

```occ
typedef int (*)(const struct cssm_list *, struct cssm_samplegroup *, void *, const struct cssm_memory_funcs *) CSSM_CHALLENGE_CALLBACK;
```
