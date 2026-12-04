---
title: "invalidReceivePortException"
path: /documentation/foundation/nsexceptionname/invalidreceiveportexception
url: https://developer.apple.com/documentation/foundation/nsexceptionname/invalidreceiveportexception
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# invalidReceivePortException

*Type Property*

Name of an exception that occurs when the receive port of an `NSConnection` has become invalid.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let invalidReceivePortException: NSExceptionName
```

## Discussion

This is a distributed objects–specific exception.

## See Also

### Type Properties

- [`characterConversionException`](characterconversionexception.md) — `NSString` raises an `NSCharacterConversionException` if a string cannot be represented in a file-system or string encoding.
- [`decimalNumberDivideByZeroException`](decimalnumberdividebyzeroexception.md) — The exception raised on divide by zero.
- [`decimalNumberExactnessException`](decimalnumberexactnessexception.md) — The exception raised if there is an exactness error.
- [`decimalNumberOverflowException`](decimalnumberoverflowexception.md) — The exception raised on overflow.
- [`decimalNumberUnderflowException`](decimalnumberunderflowexception.md) — The exception raised on underflow.
- [`destinationInvalidException`](destinationinvalidexception.md) — Name of an exception that occurs when an internal assertion fails and implies an unexpected condition within the distributed objects.
- [`fileHandleOperationException`](filehandleoperationexception.md) — Raised by `NSFileHandle` if attempts to determine file-handle type fail or if attempts to read from a file or channel fail.
- [`genericException`](genericexception.md) — A generic name for an exception.
- [`internalInconsistencyException`](internalinconsistencyexception.md) — Name of an exception that occurs when an internal assertion fails and implies an unexpected condition within the called code.
- [`invalidArchiveOperationException`](invalidarchiveoperationexception.md) — The name of the exception raised by `NSKeyedArchiver` if there is a problem creating an archive.
- [`invalidArgumentException`](invalidargumentexception.md) — Name of an exception that occurs when you pass an invalid argument to a method, such as a `nil` pointer where a non-`nil` object is required.
- [`invalidSendPortException`](invalidsendportexception.md) — Name of an exception that occurs when the send port of an `NSConnection` has become invalid.
- [`invalidUnarchiveOperationException`](invalidunarchiveoperationexception.md) — The name of the exception raised by `NSKeyedArchiver` if there is a problem extracting an archive.
- [`invocationOperationCancelledException`](invocationoperationcancelledexception.md) — The name of the exception raised if the [`result`](../nsinvocationoperation/result.md) method is called after the operation was cancelled.
- [`invocationOperationVoidResultException`](invocationoperationvoidresultexception.md) — The name of the exception raised if the [`result`](../nsinvocationoperation/result.md) method is called for an invocation method with a `void` return type.
