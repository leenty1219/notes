---
title: "init(_:attributes:)"
path: /documentation/foundation/attributedstring/init(_:attributes:)-8jqhp
url: https://developer.apple.com/documentation/foundation/attributedstring/init(_:attributes:)-8jqhp
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:attributes:)

*Initializer*

Creates an attributed string from a substring and an attribute container.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(_ substring: Substring, attributes: AttributeContainer = .init())
```

## Parameters

- `substring`: A substring to add attributes to.
- `attributes`: Attributes to apply to `substring`.

## See Also

### Creating an Attributed String

- [`init()`](init().md) — Creates an empty attributed string.
- [`init(_:)`](init(__)-8tnoq~16c19a.md) — Creates an attributed string from an attributed substring.
- [`init(_:attributes:)`](init(__attributes_)-2a45h~e2f3e6.md) — Creates an attributed string from a string and an attribute container.
- [`init(_:attributes:)`](init(__attributes_)-8l0iq~f53eb9.md) — Creates an attributed string from a character sequence and an attribute container.
- [`AttributeContainer`](../attributecontainer.md) — A container for attribute keys and values.
