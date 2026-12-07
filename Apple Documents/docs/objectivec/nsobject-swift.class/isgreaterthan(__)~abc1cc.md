---
title: "isGreaterThan(_:)"
path: /documentation/objectivec/nsobject-swift.class/isgreaterthan(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/isgreaterthan(_:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# isGreaterThan(_:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver is greater than another given object.

**Availability:** Mac Catalyst, macOS

```swift
func isGreaterThan(_ object: Any?) -> Bool
```

## Parameters

- `object`: The object with which to compare the receiver.

## Return Value

[`YES`](../yes.md) if the receiver is greater than `object`, otherwise [`NO`](../no.md).

## Discussion

During the evaluation of an `NSWhoseSpecifier` object that contains a test whose operator is `NSGreaterThanComparison`, an [`isGreaterThan(_:)`](isgreaterthan(__)~abc1cc.md) message may be sent to each potentially specified object, if the potentially specified object does not implement a [`scriptingIsGreaterThan(_:)`](scriptingisgreaterthan(__)~17e4f8.md) method and the object being tested against does not implement a [`scriptingIsLessThanOrEqual(to:)`](scriptingislessthanorequal(to_)~5aca51.md) method.

The default implementation for this method provided by `NSObject` returns [`YES`](../yes.md) if a `compare:` message sent to the same object would return `NSOrderedDescending`.
