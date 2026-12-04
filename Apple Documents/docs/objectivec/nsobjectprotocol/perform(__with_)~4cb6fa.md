---
title: "perform(_:with:)"
path: /documentation/objectivec/nsobjectprotocol/perform(_:with:)
url: https://developer.apple.com/documentation/objectivec/nsobjectprotocol/perform(_:with:)
kind: method
module: Objective-C Runtime
platforms: "iOS 1.0+, iPadOS 1.0+, Mac Catalyst 1.0+, macOS 10.0+, tvOS 1.0+, visionOS 1.0+, watchOS 1.0+"
---

# perform(_:with:)

*Instance Method*

Sends a message to the receiver with an object as the argument.

**Availability:** iOS 1.0+, iPadOS 1.0+, Mac Catalyst 1.0+, macOS 10.0+, tvOS 1.0+, visionOS 1.0+, watchOS 1.0+

```swift
func perform(_ aSelector: Selector!, with object: Any!) -> Unmanaged<AnyObject>!
```

## Parameters

- `aSelector`: A selector identifying the message to send. If `aSelector` is `NULL`, an [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) is raised.
- `object`: An object that is the sole argument of the message.

## Return Value

An object that is the result of the message.

## Discussion

This method is the same as [`perform(_:)`](perform(__)~91d546.md) except that you can supply an argument for `aSelector`. `aSelector` should identify a method that takes a single argument of type id. For methods with other argument types and return values, use [`NSInvocation`](../../foundation/nsinvocation.md).

## See Also

### Related Documentation

- [`method(for:)`](../nsobject-swift.class/method(for_)~5bbb7e.md) — Locates and returns the address of the receiver’s implementation of a method so it can be called as a function.

### Sending Messages

- [`perform(_:)`](perform(__)~91d546.md) — Sends a specified message to the receiver and returns the result of the message.
- [`perform(_:with:with:)`](perform(__with_with_)~c0d409.md) — Sends a message to the receiver with two objects as arguments.
