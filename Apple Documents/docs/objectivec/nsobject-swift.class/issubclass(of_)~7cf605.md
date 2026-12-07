---
title: "isSubclass(of:)"
path: /documentation/objectivec/nsobject-swift.class/issubclass(of:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/issubclass(of:)
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# isSubclass(of:)

*Type Method*

Returns a Boolean value that indicates whether the receiving class is a subclass of, or identical to, a given class.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class func isSubclass(of aClass: AnyClass) -> Bool
```

## Parameters

- `aClass`: A class object.

## Return Value

[`YES`](../yes.md) if the receiving class is a subclass of—or identical to—`aClass`, otherwise [`NO`](../no.md).

## See Also

### Identifying Classes

- [`superclass()`](superclass().md) — Returns the class object for the receiver’s superclass.
