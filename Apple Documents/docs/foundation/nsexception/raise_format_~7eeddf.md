---
title: "raise:format:"
path: /documentation/foundation/nsexception/raise:format:
url: https://developer.apple.com/documentation/foundation/nsexception/raise:format:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# raise:format:

*Type Method*

A convenience method that creates and raises an exception.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (void) raise:(NSExceptionName) name format:(NSString *) format;
```

## Parameters

- `name`: The name of the exception.
- `format`: A human-readable message string (that is, the exception reason) with conversion specifications for the variable arguments that follow.

## Discussion

The user-defined information is `nil` for the generated exception object.

Pass variable information to be inserted into the formatted exception reason (in the manner of `printf`) as variadic arguments.

## See Also

### Creating and Raising an NSException Object

- [`exceptionWithName:reason:userInfo:`](exceptionwithname_reason_userinfo_~555e8f.md) — Creates and returns an exception object .
- [`raise(_:format:arguments:)`](raise(__format_arguments_)~cee129.md) — Creates and raises an exception with the specified name, reason, and arguments.
- [`init(name:reason:userInfo:)`](init(name_reason_userinfo_)~88c741.md) — Initializes and returns a newly allocated exception object.
- [`raise()`](raise().md) — Raises the receiver, causing program flow to jump to the local exception handler.
