---
title: "raise()"
path: /documentation/foundation/nsexception/raise()
url: https://developer.apple.com/documentation/foundation/nsexception/raise()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# raise()

*Instance Method*

Raises the receiver, causing program flow to jump to the local exception handler.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func raise()
```

## Discussion

When there are no exception handlers in the exception handler stack, unless the exception is raised during the posting of a notification, this method calls the uncaught exception handler, in which last-minute logging can be performed. The program then terminates, regardless of the actions taken by the uncaught exception handler.

## See Also

### Creating and Raising an NSException Object

- [`raise(_:format:arguments:)`](raise(__format_arguments_)~cee129.md) — Creates and raises an exception with the specified name, reason, and arguments.
- [`init(name:reason:userInfo:)`](init(name_reason_userinfo_)~88c741.md) — Initializes and returns a newly allocated exception object.
