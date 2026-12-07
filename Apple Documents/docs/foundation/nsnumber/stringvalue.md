---
title: "stringValue"
path: /documentation/foundation/nsnumber/stringvalue
url: https://developer.apple.com/documentation/foundation/nsnumber/stringvalue
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stringValue

*Instance Property*

The number object’s value expressed as a human-readable string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var stringValue: String { get }
```

## Discussion

The string is created by invoking [`description(withLocale:)`](description(withlocale_)~61f96a.md) where locale is `nil`.

## See Also

### Retrieving String Representations

- [`description(withLocale:)`](description(withlocale_)~61f96a.md) — Returns a string that represents the contents of the number object for a given locale.
