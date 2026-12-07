---
title: "PEWriteNVRAMPropertyWithCopy"
path: /documentation/kernel/3151873-pewritenvrampropertywithcopy
url: https://developer.apple.com/documentation/kernel/3151873-pewritenvrampropertywithcopy
kind: func
module: Kernel
platforms: "macOS 10.14.4+"
---

# PEWriteNVRAMPropertyWithCopy

*Function*

**Availability:** macOS 10.14.4+

```occ
boolean_t PEWriteNVRAMPropertyWithCopy(const char *symbol, const void *value, const unsigned int len);
```

## See Also

### NVRAM

- [`PEReadNVRAMProperty`](1451596-pereadnvramproperty.md)
- [`PERemoveNVRAMProperty`](1451580-peremovenvramproperty.md)
- [`PEWriteNVRAMBooleanProperty`](1451625-pewritenvrambooleanproperty.md)
- [`PEWriteNVRAMProperty`](1451578-pewritenvramproperty.md)
