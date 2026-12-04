---
title: "init(_:)"
path: /documentation/foundation/locale/script/init(_:)
url: https://developer.apple.com/documentation/foundation/locale/script/init(_:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(_:)

*Initializer*

Creates a script from a BCP 47 identifier.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(_ identifier: String)
```

## Parameters

- `identifier`: A BCP 47 script subtag identifier, such as `Arab`, `Cyrl`, or `Latn`. This value is case-insensitive.

## See Also

### Creating a script

- [`init(stringLiteral:)`](init(stringliteral_)~548cd7.md) — Creates a script from a BCP 47 identifier as a string literal.
