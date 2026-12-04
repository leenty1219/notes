---
title: "init(name:reason:userInfo:)"
path: /documentation/foundation/nsexception/init(name:reason:userinfo:)
url: https://developer.apple.com/documentation/foundation/nsexception/init(name:reason:userinfo:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(name:reason:userInfo:)

*Initializer*

Initializes and returns a newly allocated exception object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(name aName: NSExceptionName, reason aReason: String?, userInfo aUserInfo: [AnyHashable : Any]? = nil)
```

## Parameters

- `aName`: The name of the exception.
- `aReason`: A human-readable message string summarizing the reason for the exception.
- `aUserInfo`: A dictionary containing user-defined information relating to the exception

## Return Value

The created `NSException` object or `nil` if the object couldn’t be created.

## Discussion

This is the designated initializer.

## See Also

### Creating and Raising an NSException Object

- [`raise(_:format:arguments:)`](raise(__format_arguments_)~cee129.md) — Creates and raises an exception with the specified name, reason, and arguments.
- [`raise()`](raise().md) — Raises the receiver, causing program flow to jump to the local exception handler.
