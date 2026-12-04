---
title: "enableSuddenTermination()"
path: /documentation/foundation/processinfo/enablesuddentermination()
url: https://developer.apple.com/documentation/foundation/processinfo/enablesuddentermination()
kind: method
module: Foundation
platforms: "macOS 10.6+"
---

# enableSuddenTermination()

*Instance Method*

Enables the application for quick killing using sudden termination.

**Availability:** macOS 10.6+

```swift
func enableSuddenTermination()
```

## Discussion

This method decrements the sudden termination counter. When the termination counter reaches `0` the application allows sudden termination.

By default the sudden termination counter is set to 1. This can be overridden in your application Info.plist. See [Support Sudden Termination](../processinfo.md#Support-Sudden-Termination) for more information and debugging suggestions.

## See Also

### Working with sudden application termination

- [`disableSuddenTermination()`](disablesuddentermination().md) — Disables the application for quickly killing using sudden termination.
