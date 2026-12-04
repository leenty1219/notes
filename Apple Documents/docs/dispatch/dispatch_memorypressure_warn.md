---
title: "DISPATCH_MEMORYPRESSURE_WARN"
path: /documentation/dispatch/dispatch_memorypressure_warn
url: https://developer.apple.com/documentation/dispatch/dispatch_memorypressure_warn
kind: var
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DISPATCH_MEMORYPRESSURE_WARN

*Global Variable*

The system memory pressure condition is at the warning stage.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var DISPATCH_MEMORYPRESSURE_WARN: Int32 { get }
```

## Discussion

Apps should release memory that they do not need right now.

## See Also

### Memory Pressure Event Flags

- [`DISPATCH_MEMORYPRESSURE_NORMAL`](dispatch_memorypressure_normal.md) — The system memory pressure condition has returned to normal.
- [`DISPATCH_MEMORYPRESSURE_CRITICAL`](dispatch_memorypressure_critical.md) — The system memory pressure condition is at the critical stage.
