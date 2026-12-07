---
title: "homeDirectory(forUser:)"
path: /documentation/foundation/url/homedirectory(foruser:)
url: https://developer.apple.com/documentation/foundation/url/homedirectory(foruser:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# homeDirectory(forUser:)

*Type Method*

Returns the home directory for the specified user.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func homeDirectory(forUser user: String) -> URL?
```

## Parameters

- `user`: The system user name for a given user.

## Return Value

The home directory for the specified user.

## See Also

### Accessing home and user directories

- [`currentDirectory()`](currentdirectory().md) — Returns the working directory of the current process.
- [`homeDirectory`](homedirectory.md) — The home directory for the current user.
