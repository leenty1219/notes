---
title: "NSModelPathKey"
path: /documentation/coredata/nsmodelpathkey
url: https://developer.apple.com/documentation/coredata/nsmodelpathkey
kind: var
module: Core Data
platforms: "macOS 10.6+ (deprecated 10.13)"
---

# NSModelPathKey

*Global Variable*

Dictionary key for the managed object model path (an instance of `NSURL`) extracted from an external record file.

**Availability:** macOS 10.6+ (deprecated 10.13)

```swift
let NSModelPathKey: String
```

## Discussion

This is resolved to the `model.mom` path contained in the external record file directory.

## See Also

### Constants

- [`NSEntityNameInPathKey`](nsentitynameinpathkey.md) — Dictionary key for the entity name extracted from an external record file. *(deprecated)*
- [`NSStoreUUIDInPathKey`](nsstoreuuidinpathkey.md) — Dictionary key for the store UUID extracted from an external record file. *(deprecated)*
- [`NSStorePathKey`](nsstorepathkey.md) — Dictionary key for the store path (an instance of `NSURL`) extracted from an external record file. *(deprecated)*
- [`NSObjectURIKey`](nsobjecturikey.md) — Dictionary key for the object URI extracted from an external record file. *(deprecated)*
