---
title: "isEqual(to:)"
path: /documentation/objectivec/nsobject-swift.class/isequal(to:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/isequal(to:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# isEqual(to:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver is equal to another given object.

**Availability:** Mac Catalyst, macOS

```swift
func isEqual(to object: Any?) -> Bool
```

## Parameters

- `object`: The object with which to compare the receiver.

## Return Value

[`YES`](../yes.md) if the receiver is equal to `object`, otherwise [`NO`](../no.md). In effect returns [`NO`](../no.md) if receiver is `nil`.

## Discussion

During the evaluation of an `NSWhoseSpecifier` object that contains a test whose operator is `NSEqualToComparison`, an [`isEqual(to:)`](isequal(to_)~36f94a.md) message may be sent to each potentially specified object, if neither the potentially specified object nor the object being tested against implements a [`scriptingIsEqual(to:)`](scriptingisequal(to_)~e9a366.md) method.

The default implementation for this method provided by `NSObject` returns [`YES`](../yes.md) if an `isEqualTo:` message sent to the same object would return [`YES`](../yes.md).
