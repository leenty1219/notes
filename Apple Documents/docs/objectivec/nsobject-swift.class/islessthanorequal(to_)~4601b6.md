---
title: "isLessThanOrEqual(to:)"
path: /documentation/objectivec/nsobject-swift.class/islessthanorequal(to:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/islessthanorequal(to:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# isLessThanOrEqual(to:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver is less than or equal to another given object.

**Availability:** Mac Catalyst, macOS

```swift
func isLessThanOrEqual(to object: Any?) -> Bool
```

## Parameters

- `object`: The object with which to compare the receiver.

## Return Value

[`YES`](../yes.md) if the receiver is less than or equal to `object`, otherwise [`NO`](../no.md).

## Discussion

During the evaluation of an `NSWhoseSpecifier` object that contains a test whose operator is `NSLessThanOrEqualToComparison`, an [`isLessThanOrEqual(to:)`](islessthanorequal(to_)~4601b6.md) message may be sent to each potentially specified object, if the potentially specified object does not implement a [`scriptingIsLessThanOrEqual(to:)`](scriptingislessthanorequal(to_)~5aca51.md) method and the object being tested against does not implement a [`scriptingIsGreaterThan(_:)`](scriptingisgreaterthan(__)~17e4f8.md) method.

The default implementation for this method provided by `NSObject` method returns [`YES`](../yes.md) if a `compare:` message sent to the same object would return `NSOrderedAscending` or `NSOrderedSame`.
