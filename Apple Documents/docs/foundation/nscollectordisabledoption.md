---
title: "NSCollectorDisabledOption"
path: /documentation/foundation/nscollectordisabledoption
url: https://developer.apple.com/documentation/foundation/nscollectordisabledoption
kind: var
module: Foundation
platforms: "macOS 10.0+"
---

# NSCollectorDisabledOption

*Global Variable*

Specifies that the block is retained, and therefore ineligible for collection. Specifying this option is equivalent to invoking [`disableCollectorForPointer:`](nsgarbagecollector/disablecollectorforpointer_~2698c1.md) with the returned block as the argument.

**Availability:** macOS 10.0+

```swift
var NSCollectorDisabledOption: Int { get }
```

## See Also

### Constants

- [`NSScannedOption`](nsscannedoption.md) — Specifies allocation of scanned memory.
