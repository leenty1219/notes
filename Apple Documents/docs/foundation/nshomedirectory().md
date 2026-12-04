---
title: "NSHomeDirectory()"
path: /documentation/foundation/nshomedirectory()
url: https://developer.apple.com/documentation/foundation/nshomedirectory()
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSHomeDirectory()

*Function*

Returns the path to either the user’s or application’s home directory, depending on the platform.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSHomeDirectory() -> String
```

## Return Value

The path to the current home directory.

## Discussion

In iOS, the home directory is the application’s sandbox directory. In macOS, it’s the application’s sandbox directory, or the current user’s home directory if the application isn’t in a sandbox.

## See Also

### Accessing user directories

- [`homeDirectoryForCurrentUser`](filemanager/homedirectoryforcurrentuser.md) — The home directory for the current user.
- [`NSUserName()`](nsusername().md) — Returns the logon name of the current user.
- [`NSFullUserName()`](nsfullusername().md) — Returns a string containing the full name of the current user.
- [`homeDirectory(forUser:)`](filemanager/homedirectory(foruser_)~c970c9.md) — Returns the home directory for the specified user.
- [`NSHomeDirectoryForUser(_:)`](nshomedirectoryforuser(__)~1b0d22.md) — Returns the path to a given user’s home directory.
- [`temporaryDirectory`](filemanager/temporarydirectory.md) — The temporary directory for the current user.
- [`NSTemporaryDirectory()`](nstemporarydirectory().md) — Returns the path of the temporary directory for the current user.
