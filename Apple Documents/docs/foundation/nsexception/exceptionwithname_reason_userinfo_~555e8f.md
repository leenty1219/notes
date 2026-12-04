---
title: "exceptionWithName:reason:userInfo:"
path: /documentation/foundation/nsexception/exceptionwithname:reason:userinfo:
url: https://developer.apple.com/documentation/foundation/nsexception/exceptionwithname:reason:userinfo:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# exceptionWithName:reason:userInfo:

*Type Method*

Creates and returns an exception object .

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (NSException *) exceptionWithName:(NSExceptionName) name reason:(NSString *) reason userInfo:(NSDictionary *) userInfo;
```

## Parameters

- `name`: The name of the exception.
- `reason`: A human-readable message string summarizing the reason for the exception.
- `userInfo`: A dictionary containing user-defined information relating to the exception

## Return Value

The created `NSException` object or `nil` if the object couldn’t be created.

## See Also

### Related Documentation

- [`userInfo`](userinfo-swift.property.md) — A dictionary containing application-specific data pertaining to the receiver.
- [`reason`](reason-swift.property.md) — A string containing a “human-readable” reason for the receiver.
- [Exception Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Exceptions/Exceptions.html#//apple_ref/doc/uid/10000012i)
- [`name`](name-swift.property.md) — A string used to uniquely identify the receiver.

### Creating and Raising an NSException Object

- [`raise:format:`](raise_format_~7eeddf.md) — A convenience method that creates and raises an exception.
- [`raise(_:format:arguments:)`](raise(__format_arguments_)~cee129.md) — Creates and raises an exception with the specified name, reason, and arguments.
- [`init(name:reason:userInfo:)`](init(name_reason_userinfo_)~88c741.md) — Initializes and returns a newly allocated exception object.
- [`raise()`](raise().md) — Raises the receiver, causing program flow to jump to the local exception handler.
