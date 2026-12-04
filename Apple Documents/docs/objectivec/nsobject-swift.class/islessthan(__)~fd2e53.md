---
title: "isLessThan(_:)"
path: /documentation/objectivec/nsobject-swift.class/islessthan(_:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/islessthan(_:)
kind: method
module: Objective-C Runtime
platforms: "Mac Catalyst, macOS"
---

# isLessThan(_:)

*Instance Method*

Returns a Boolean value that indicates whether the receiver is less than another given object.

**Availability:** Mac Catalyst, macOS

```swift
func isLessThan(_ object: Any?) -> Bool
```

## Parameters

- `object`: The object with which to compare the receiver.

## Return Value

[`YES`](../yes.md) if the receiver is less than `object`, otherwise [`NO`](../no.md).

## Discussion

During the evaluation of an `NSWhoseSpecifier` object that contains a test whose operator is `NSLessThanComparison`, an [`isLessThan(_:)`](islessthan(__)~fd2e53.md) message may be sent to each potentially specified object, if the potentially specified object does not implement a [`scriptingIsLessThan(_:)`](scriptingislessthan(__)~282441.md) method and the object being tested against does not implement a [`scriptingIsGreaterThanOrEqual(to:)`](scriptingisgreaterthanorequal(to_)~8a48ea.md) method.

The default implementation for this method provided by `NSObject` method returns [`YES`](../yes.md) if a `compare:` message sent to the same object would return `NSOrderedAscending`.
