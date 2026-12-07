---
title: "NSTemporaryDirectory()"
path: /documentation/foundation/nstemporarydirectory()
url: https://developer.apple.com/documentation/foundation/nstemporarydirectory()
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSTemporaryDirectory()

*Function*

Returns the path of the temporary directory for the current user.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSTemporaryDirectory() -> String
```

## Return Value

A string containing the path of the temporary directory for the current user.

## Discussion

See the [`FileManager`](filemanager.md) method [`url(for:in:appropriateFor:create:)`](filemanager/url(for_in_appropriatefor_create_)~976d40.md) for the preferred means of finding the correct temporary directory.

For more information about temporary files, see [File System Programming Guide](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40010672).

## See Also

### Related Documentation

- [`NSSearchPathForDirectoriesInDomains(_:_:_:)`](nssearchpathfordirectoriesindomains(______)~97a2d3.md) — Creates a list of directory search paths.

### Accessing user directories

- [`homeDirectoryForCurrentUser`](filemanager/homedirectoryforcurrentuser.md) — The home directory for the current user.
- [`NSHomeDirectory()`](nshomedirectory().md) — Returns the path to either the user’s or application’s home directory, depending on the platform.
- [`NSUserName()`](nsusername().md) — Returns the logon name of the current user.
- [`NSFullUserName()`](nsfullusername().md) — Returns a string containing the full name of the current user.
- [`homeDirectory(forUser:)`](filemanager/homedirectory(foruser_)~c970c9.md) — Returns the home directory for the specified user.
- [`NSHomeDirectoryForUser(_:)`](nshomedirectoryforuser(__)~1b0d22.md) — Returns the path to a given user’s home directory.
- [`temporaryDirectory`](filemanager/temporarydirectory.md) — The temporary directory for the current user.
