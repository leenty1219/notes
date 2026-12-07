---
title: "perform(_:with:with:)"
path: /documentation/objectivec/nsobjectprotocol/perform(_:with:with:)
url: https://developer.apple.com/documentation/objectivec/nsobjectprotocol/perform(_:with:with:)
kind: method
module: Objective-C Runtime
platforms: "iOS 1.0+, iPadOS 1.0+, Mac Catalyst 1.0+, macOS 10.0+, tvOS 1.0+, visionOS 1.0+, watchOS 1.0+"
---

# perform(_:with:with:)

*Instance Method*

Sends a message to the receiver with two objects as arguments.

**Availability:** iOS 1.0+, iPadOS 1.0+, Mac Catalyst 1.0+, macOS 10.0+, tvOS 1.0+, visionOS 1.0+, watchOS 1.0+

```swift
func perform(_ aSelector: Selector!, with object1: Any!, with object2: Any!) -> Unmanaged<AnyObject>!
```

## Parameters

- `aSelector`: A selector identifying the message to send. If `aSelector` is `NULL`, an [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) is raised.
- `object1`: An object that is the first argument of the message.
- `object2`: An object that is the second argument of the message

## Return Value

An object that is the result of the message.

## Discussion

This method is the same as [`perform(_:)`](perform(__)~91d546.md) except that you can supply two arguments for `aSelector`. `aSelector` should identify a method that can take two arguments of type id. For methods with other argument types and return values, use [`NSInvocation`](../../foundation/nsinvocation.md).

## See Also

### Related Documentation

- [`method(for:)`](../nsobject-swift.class/method(for_)~5bbb7e.md) — Locates and returns the address of the receiver’s implementation of a method so it can be called as a function.

### Sending Messages

- [`perform(_:)`](perform(__)~91d546.md) — Sends a specified message to the receiver and returns the result of the message.
- [`perform(_:with:)`](perform(__with_)~4cb6fa.md) — Sends a message to the receiver with an object as the argument.
