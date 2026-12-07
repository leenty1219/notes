---
title: "homeDirectoryForCurrentUser"
path: /documentation/foundation/filemanager/homedirectoryforcurrentuser
url: https://developer.apple.com/documentation/foundation/filemanager/homedirectoryforcurrentuser
kind: property
module: Foundation
platforms: "macOS 10.12+"
---

# homeDirectoryForCurrentUser

*Instance Property*

The home directory for the current user.

**Availability:** macOS 10.12+

```swift
var homeDirectoryForCurrentUser: URL { get }
```

## See Also

### Accessing user directories

- [`NSHomeDirectory()`](../nshomedirectory().md) — Returns the path to either the user’s or application’s home directory, depending on the platform.
- [`NSUserName()`](../nsusername().md) — Returns the logon name of the current user.
- [`NSFullUserName()`](../nsfullusername().md) — Returns a string containing the full name of the current user.
- [`homeDirectory(forUser:)`](homedirectory(foruser_)~c970c9.md) — Returns the home directory for the specified user.
- [`NSHomeDirectoryForUser(_:)`](../nshomedirectoryforuser(__)~1b0d22.md) — Returns the path to a given user’s home directory.
- [`temporaryDirectory`](temporarydirectory.md) — The temporary directory for the current user.
- [`NSTemporaryDirectory()`](../nstemporarydirectory().md) — Returns the path of the temporary directory for the current user.
