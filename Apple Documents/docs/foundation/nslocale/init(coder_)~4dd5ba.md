---
title: "init(coder:)"
path: /documentation/foundation/nslocale/init(coder:)
url: https://developer.apple.com/documentation/foundation/nslocale/init(coder:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(coder:)

*Initializer*

Returns a locale initialized from data in the given unarchiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(coder: NSCoder)
```

## Parameters

- `coder`: The decoder to use during initialization.

## Return Value

The initialized locale.

## See Also

### Related Documentation

- [Archives and Serializations Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Archiving/Archiving.html#//apple_ref/doc/uid/10000047i)

### Initializing a Locale

- [`init(localeIdentifier:)`](init(localeidentifier_)~e2a442.md) — Initializes a locale using a given locale identifier.
