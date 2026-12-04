---
title: "stringRepresentation"
path: /documentation/healthkit/hkfhirversion/stringrepresentation
url: https://developer.apple.com/documentation/healthkit/hkfhirversion/stringrepresentation
kind: property
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+"
---

# stringRepresentation

*Instance Property*

A string representation of the version.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+

```swift
var stringRepresentation: String { get }
```

## Discussion

The string representation uses the following format: `<major>.<minor>.<patch>`.

## See Also

### Accessing Version Data

- [`majorVersion`](majorversion.md) — The standard’s major version number.
- [`minorVersion`](minorversion.md) — The standard’s minor version number.
- [`patchVersion`](patchversion.md) — The standard’s patch version number.
