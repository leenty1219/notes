---
title: "isGreaterThanOrEqual(to:)"
path: /documentation/objectivec/nsobject-swift.class/isgreaterthanorequal(to:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/isgreaterthanorequal(to:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# isGreaterThanOrEqual(to:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver is greater than or equal to another given object.

**Availability:** Mac Catalyst, macOS

```swift
func isGreaterThanOrEqual(to object: Any?) -> Bool
```

## Parameters

- `object`: The object with which to compare the receiver.

## Return Value

[`YES`](../yes.md) if the receiver is greater than or equal to `object`, otherwise [`NO`](../no.md).

## Discussion

During the evaluation of an `NSWhoseSpecifier` object that contains a test whose operator is `NSGreaterThanOrEqualToComparison`, an[`isGreaterThanOrEqual(to:)`](isgreaterthanorequal(to_)~668818.md) message may be sent to each potentially specified object, if the potentially specified object does not implement a [`scriptingIsGreaterThanOrEqual(to:)`](scriptingisgreaterthanorequal(to_)~8a48ea.md) method and the object being tested against does not implement a [`scriptingIsLessThan(_:)`](scriptingislessthan(__)~282441.md) method.

The default implementation for this method provided by `NSObject` returns [`YES`](../yes.md) if a `compare:` message sent to the same object would return `NSOrderedSame` or `NSOrderedDescending`.
