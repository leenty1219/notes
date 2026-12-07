---
title: "resolveClassMethod(_:)"
path: /documentation/objectivec/nsobject-swift.class/resolveclassmethod(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/resolveclassmethod(_:)
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# resolveClassMethod(_:)

*Type Method*

Dynamically provides an implementation for a given selector for a class method.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class func resolveClassMethod(_ sel: Selector!) -> Bool
```

## Parameters

- `sel`: The name of a selector to resolve.

## Return Value

[`YES`](../yes.md) if the method was found and added to the receiver, otherwise [`NO`](../no.md).

## Discussion

This method allows you to dynamically provide an implementation for a given selector. See [`resolveInstanceMethod(_:)`](resolveinstancemethod(__)~ee5355.md) for further discussion.

## See Also

### Dynamically Resolving Methods

- [`resolveInstanceMethod(_:)`](resolveinstancemethod(__)~ee5355.md) — Dynamically provides an implementation for a given selector for an instance method.
