---
title: "exceptionHandler(_:shouldHandle:mask:)"
path: /documentation/objectivec/nsobject-swift.class/exceptionhandler(_:shouldhandle:mask:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/exceptionhandler(_:shouldhandle:mask:)
kind: method
module: Objective-C Runtime
platforms: "macOS"
---

# exceptionHandler(_:shouldHandle:mask:)

*Instance Method*

Implemented by the delegate to evaluate whether the delegating exception handler should handle a given exception.

**Availability:** macOS

```swift
func exceptionHandler(_ sender: NSExceptionHandler!, shouldHandle exception: NSException!, mask aMask: Int) -> Bool
```

## Parameters

- `sender`: The [`NSExceptionHandler`](../../exceptionhandling/nsexceptionhandler.md) object sending the message.
- `exception`: An [`NSException`](../../foundation/nsexception.md) object describing the exception to be evaluated.
- `aMask`: The bit mask indicating the types of exceptions handled by the [`NSExceptionHandler`](../../exceptionhandling/nsexceptionhandler.md) object. See Logging and Handling Constants and System Hang Constants for descriptions of the possible `enum` constants.

## Return Value

[`YES`](../yes.md) to have the [`NSExceptionHandler`](../../exceptionhandling/nsexceptionhandler.md) object handle the exception, [`NO`](../no.md) otherwise.
