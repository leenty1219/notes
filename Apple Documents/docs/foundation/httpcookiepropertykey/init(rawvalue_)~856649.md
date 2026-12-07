---
title: "init(rawValue:)"
path: /documentation/foundation/httpcookiepropertykey/init(rawvalue:)
url: https://developer.apple.com/documentation/foundation/httpcookiepropertykey/init(rawvalue:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(rawValue:)

*Initializer*

Creates an HTTP cookie property key using the given string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(rawValue: String)
```

## Parameters

- `rawValue`: The string to use as a key.

## Discussion

You can use this initializer to create HTTP cookie property keys that aren’t already represented by the predefined constants.

## See Also

### Creating custom cookie property keys

- [`init(_:)`](init(__)~00a2b9.md) — Creates an HTTP cookie property key using the given string.
