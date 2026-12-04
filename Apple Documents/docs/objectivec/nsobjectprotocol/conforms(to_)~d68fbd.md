---
title: "conforms(to:)"
path: /documentation/objectivec/nsobjectprotocol/conforms(to:)
url: https://developer.apple.com/documentation/objectivec/nsobjectprotocol/conforms(to:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# conforms(to:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver conforms to a given protocol.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func conforms(to aProtocol: Protocol) -> Bool
```

## Parameters

- `aProtocol`: A protocol object that represents a particular protocol.

## Return Value

[`YES`](../yes.md) if the receiver conforms to `aProtocol`, otherwise [`NO`](../no.md).

## Discussion

This method works identically to the [`conforms(to:)`](../nsobject-swift.class/conforms(to_)~d68fbd.md) class method declared in [`NSObject`](../nsobject-swift.class.md). It’s provided as a convenience so that you don’t need to get the class object to find out whether an instance can respond to a given set of messages.

## See Also

### Testing Object Inheritance, Behavior, and Conformance

- [`isKind(of:)`](iskind(of_)~e11286.md) — Returns a Boolean value that indicates whether the receiver is an instance of given class or an instance of any class that inherits from that class.
- [`isMember(of:)`](ismember(of_)~8168a8.md) — Returns a Boolean value that indicates whether the receiver is an instance of a given class.
- [`responds(to:)`](responds(to_)~cadf98.md) — Returns a Boolean value that indicates whether the receiver implements or inherits a method that can respond to a specified message.
