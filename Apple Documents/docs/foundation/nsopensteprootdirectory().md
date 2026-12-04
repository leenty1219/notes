---
title: "NSOpenStepRootDirectory()"
path: /documentation/foundation/nsopensteprootdirectory()
url: https://developer.apple.com/documentation/foundation/nsopensteprootdirectory()
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSOpenStepRootDirectory()

*Function*

Returns the root directory of the user’s system.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSOpenStepRootDirectory() -> String
```

## Return Value

A string identifying the root directory of the user’s system.

## Discussion

For more information on file system utilities, see Low-Level File Management Programming Topics.

## See Also

### Related Documentation

- [`NSHomeDirectory()`](nshomedirectory().md) — Returns the path to either the user’s or application’s home directory, depending on the platform.
- [`NSHomeDirectoryForUser(_:)`](nshomedirectoryforuser(__)~1b0d22.md) — Returns the path to a given user’s home directory.

### Locating system directories

- [`url(for:in:appropriateFor:create:)`](filemanager/url(for_in_appropriatefor_create_)~976d40.md) — Locates and optionally creates the specified common directory in a domain.
- [`urls(for:in:)`](filemanager/urls(for_in_)~7e07ad.md) — Returns an array of URLs for the specified common directory in the requested domains.
- [`NSSearchPathForDirectoriesInDomains(_:_:_:)`](nssearchpathfordirectoriesindomains(______)~97a2d3.md) — Creates a list of directory search paths.
