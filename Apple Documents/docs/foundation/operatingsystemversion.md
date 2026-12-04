---
title: "OperatingSystemVersion"
path: /documentation/foundation/operatingsystemversion
url: https://developer.apple.com/documentation/foundation/operatingsystemversion
kind: struct
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# OperatingSystemVersion

*Structure*

A structure that contains version information about the currently executing operating system, including major, minor, and patch version numbers.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct OperatingSystemVersion
```

## Overview

Use the [`ProcessInfo`](processinfo.md) property [`operatingSystemVersion`](processinfo/operatingsystemversion.md) to fetch an instance of this type. You can also pass this type to [`isOperatingSystemAtLeast(_:)`](processinfo/isoperatingsystematleast(__)~d3496c.md) to determine whether the current operating system version is the same or later than the given value.

## Topics

### Creating an Operating System Version

- [`init()`](operatingsystemversion/init().md) — Creates an empty operating system version.
- [`init(majorVersion:minorVersion:patchVersion:)`](operatingsystemversion/init(majorversion_minorversion_patchversion_)~7c8958.md) — Creates an operating system version with the provided values.

### Version Components

- [`majorVersion`](operatingsystemversion/majorversion.md) — The major release number, such as 10 in version 10.9.3.
- [`minorVersion`](operatingsystemversion/minorversion.md) — The minor release number, such as 9 in version 10.9.3.
- [`patchVersion`](operatingsystemversion/patchversion.md) — The update release number, such as 3 in version 10.9.3.
- [`majorVersion`](operatingsystemversion/majorversion.md) — The major release number, such as 10 in version 10.9.3.
- [`minorVersion`](operatingsystemversion/minorversion.md) — The minor release number, such as 9 in version 10.9.3.
- [`patchVersion`](operatingsystemversion/patchversion.md) — The update release number, such as 3 in version 10.9.3.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting host information

- [`hostName`](processinfo/hostname.md) — The name of the host computer on which the process is executing.
- [`operatingSystemVersionString`](processinfo/operatingsystemversionstring.md) — A string containing the version of the operating system on which the process is executing.
- [`operatingSystemVersion`](processinfo/operatingsystemversion.md) — The version of the operating system on which the process is executing.
- [`isOperatingSystemAtLeast(_:)`](processinfo/isoperatingsystematleast(__)~d3496c.md) — Returns a Boolean value indicating whether the version of the operating system on which the process is executing is the same or later than the given version.
- [`operatingSystem()`](processinfo/operatingsystem().md) — Returns a constant to indicate the operating system on which the process is executing. *(deprecated)*
- [Anonymous](1552984-anonymous.md) — The following constants are provided by the `NSProcessInfo` class as return values for [`operatingSystem()`](processinfo/operatingsystem().md).
- [`operatingSystemName()`](processinfo/operatingsystemname().md) — Returns a string containing the name of the operating system on which the process is executing. *(deprecated)*
