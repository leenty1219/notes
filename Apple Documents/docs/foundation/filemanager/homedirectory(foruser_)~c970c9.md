---
title: "homeDirectory(forUser:)"
path: /documentation/foundation/filemanager/homedirectory(foruser:)
url: https://developer.apple.com/documentation/foundation/filemanager/homedirectory(foruser:)
kind: method
module: Foundation
platforms: "macOS 10.12+"
---

# homeDirectory(forUser:)

*Instance Method*

Returns the home directory for the specified user.

**Availability:** macOS 10.12+

```swift
func homeDirectory(forUser userName: String) -> URL?
```

## Parameters

- `userName`: The username of the owner of the desired home directory.

## Return Value

A URL object containing the location of the specified user’s home directory, or `nil` if no such user exists or the user’s home directory is not available.

## See Also

### Accessing user directories

- [`homeDirectoryForCurrentUser`](homedirectoryforcurrentuser.md) — The home directory for the current user.
- [`NSHomeDirectory()`](../nshomedirectory().md) — Returns the path to either the user’s or application’s home directory, depending on the platform.
- [`NSUserName()`](../nsusername().md) — Returns the logon name of the current user.
- [`NSFullUserName()`](../nsfullusername().md) — Returns a string containing the full name of the current user.
- [`NSHomeDirectoryForUser(_:)`](../nshomedirectoryforuser(__)~1b0d22.md) — Returns the path to a given user’s home directory.
- [`temporaryDirectory`](temporarydirectory.md) — The temporary directory for the current user.
- [`NSTemporaryDirectory()`](../nstemporarydirectory().md) — Returns the path of the temporary directory for the current user.
