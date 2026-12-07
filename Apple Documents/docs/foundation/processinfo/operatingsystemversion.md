---
title: "operatingSystemVersion"
path: /documentation/foundation/processinfo/operatingsystemversion
url: https://developer.apple.com/documentation/foundation/processinfo/operatingsystemversion
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# operatingSystemVersion

*Instance Property*

The version of the operating system on which the process is executing.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var operatingSystemVersion: OperatingSystemVersion { get }
```

## See Also

### Getting host information

- [`hostName`](hostname.md) — The name of the host computer on which the process is executing.
- [`operatingSystemVersionString`](operatingsystemversionstring.md) — A string containing the version of the operating system on which the process is executing.
- [`isOperatingSystemAtLeast(_:)`](isoperatingsystematleast(__)~d3496c.md) — Returns a Boolean value indicating whether the version of the operating system on which the process is executing is the same or later than the given version.
- [`OperatingSystemVersion`](../operatingsystemversion.md) — A structure that contains version information about the currently executing operating system, including major, minor, and patch version numbers.
- [`operatingSystem()`](operatingsystem().md) — Returns a constant to indicate the operating system on which the process is executing. *(deprecated)*
- [Anonymous](../1552984-anonymous.md) — The following constants are provided by the `NSProcessInfo` class as return values for [`operatingSystem()`](operatingsystem().md).
- [`operatingSystemName()`](operatingsystemname().md) — Returns a string containing the name of the operating system on which the process is executing. *(deprecated)*
