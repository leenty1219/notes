---
title: "subscript(_:)"
path: /documentation/foundation/nsmutabledictionary/subscript(_:)
url: https://developer.apple.com/documentation/foundation/nsmutabledictionary/subscript(_:)
kind: subscript
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# subscript(_:)

*Instance Subscript*

Accesses the value associated with a given key.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@objc override dynamic subscript(key: Any) -> Any? { get set }
```

## Parameters

- `key`: The key whose value you want to retrieve.

## Return Value

The value associated with the key, or `nil` if no value is associated with the key.
