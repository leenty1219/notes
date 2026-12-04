---
title: "temporaryDirectory"
path: /documentation/foundation/filemanager/temporarydirectory
url: https://developer.apple.com/documentation/foundation/filemanager/temporarydirectory
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# temporaryDirectory

*Instance Property*

The temporary directory for the current user.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var temporaryDirectory: URL { get }
```

## Mentioned in

- [Using the file system effectively](../using-the-file-system-effectively.md)

## See Also

### Accessing user directories

- [`homeDirectoryForCurrentUser`](homedirectoryforcurrentuser.md) — The home directory for the current user.
- [`NSHomeDirectory()`](../nshomedirectory().md) — Returns the path to either the user’s or application’s home directory, depending on the platform.
- [`NSUserName()`](../nsusername().md) — Returns the logon name of the current user.
- [`NSFullUserName()`](../nsfullusername().md) — Returns a string containing the full name of the current user.
- [`homeDirectory(forUser:)`](homedirectory(foruser_)~c970c9.md) — Returns the home directory for the specified user.
- [`NSHomeDirectoryForUser(_:)`](../nshomedirectoryforuser(__)~1b0d22.md) — Returns the path to a given user’s home directory.
- [`NSTemporaryDirectory()`](../nstemporarydirectory().md) — Returns the path of the temporary directory for the current user.
