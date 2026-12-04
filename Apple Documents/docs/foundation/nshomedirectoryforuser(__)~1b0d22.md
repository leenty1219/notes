---
title: "NSHomeDirectoryForUser(_:)"
path: /documentation/foundation/nshomedirectoryforuser(_:)
url: https://developer.apple.com/documentation/foundation/nshomedirectoryforuser(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSHomeDirectoryForUser(_:)

*Function*

Returns the path to a given user’s home directory.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSHomeDirectoryForUser(_ userName: String?) -> String?
```

## Parameters

- `userName`: The name of a user.

## Return Value

The path to the home directory for the user specified by `userName`.

## Discussion

For more information on file system utilities, see Low-Level File Management Programming Topics.

## See Also

### Accessing user directories

- [`homeDirectoryForCurrentUser`](filemanager/homedirectoryforcurrentuser.md) — The home directory for the current user.
- [`NSHomeDirectory()`](nshomedirectory().md) — Returns the path to either the user’s or application’s home directory, depending on the platform.
- [`NSUserName()`](nsusername().md) — Returns the logon name of the current user.
- [`NSFullUserName()`](nsfullusername().md) — Returns a string containing the full name of the current user.
- [`homeDirectory(forUser:)`](filemanager/homedirectory(foruser_)~c970c9.md) — Returns the home directory for the specified user.
- [`temporaryDirectory`](filemanager/temporarydirectory.md) — The temporary directory for the current user.
- [`NSTemporaryDirectory()`](nstemporarydirectory().md) — Returns the path of the temporary directory for the current user.
