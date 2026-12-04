---
title: "init(_:)"
path: /documentation/foundation/locale/collation-swift.struct/init(_:)
url: https://developer.apple.com/documentation/foundation/locale/collation-swift.struct/init(_:)
kind: init
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# init(_:)

*Initializer*

Creates a collation from a BCP 47 identifier.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
init(_ identifier: String)
```

## Parameters

- `identifier`: The BCP 47 collation identifier, like `standard` for a language’s standard ordering, or `phonetic` for phonetic ordering.

## See Also

### Creating a collation

- [`init(stringLiteral:)`](init(stringliteral_)~548cd7.md) — Creates a collation from a BCP 47 identifier as a string literal.
