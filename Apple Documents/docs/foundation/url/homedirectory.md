---
title: "homeDirectory"
path: /documentation/foundation/url/homedirectory
url: https://developer.apple.com/documentation/foundation/url/homedirectory
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# homeDirectory

*Type Property*

The home directory for the current user.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static var homeDirectory: URL { get }
```

## Discussion

This URL is the equivalent of the shell value `~/`.

Complexity: `O(1)`.

## See Also

### Accessing home and user directories

- [`currentDirectory()`](currentdirectory().md) — Returns the working directory of the current process.
- [`homeDirectory(forUser:)`](homedirectory(foruser_)~c970c9.md) — Returns the home directory for the specified user.
