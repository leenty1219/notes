---
title: "class()"
path: /documentation/foundation/nsproxy/class()
url: https://developer.apple.com/documentation/foundation/nsproxy/class()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# class()

*Type Method*

Returns `self` (the class object).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func `class`() -> AnyClass
```

## Return Value

`self`. Because this is a class method, it returns the class object

## See Also

### Describing a Proxy Class or Object

- [`description`](description.md) — A string containing the real class name and the id of the receiver as a hexadecimal number.
- [`debugDescription`](debugdescription.md) — A string containing a human-readable description of the receiver suitable for debugging.
