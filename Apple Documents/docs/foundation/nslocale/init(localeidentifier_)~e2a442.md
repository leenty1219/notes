---
title: "init(localeIdentifier:)"
path: /documentation/foundation/nslocale/init(localeidentifier:)
url: https://developer.apple.com/documentation/foundation/nslocale/init(localeidentifier:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(localeIdentifier:)

*Initializer*

Initializes a locale using a given locale identifier.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(localeIdentifier string: String)
```

## Parameters

- `string`: The identifier for the new locale.

## Return Value

The initialized locale.

## Discussion

This method is the designated initializer for this class.

## See Also

### Related Documentation

- [Internationalization and Localization Guide](https://developer.apple.com/library/archive/documentation/MacOSX/Conceptual/BPInternational/Introduction/Introduction.html#//apple_ref/doc/uid/10000171i)
- [Data Formatting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DataFormatting/DataFormatting.html#//apple_ref/doc/uid/10000029i)

### Initializing a Locale

- [`init(coder:)`](init(coder_)~4dd5ba.md) — Returns a locale initialized from data in the given unarchiver.
