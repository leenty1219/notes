---
title: "init(source:version:productType:operatingSystemVersion:)"
path: /documentation/healthkit/hksourcerevision/init(source:version:producttype:operatingsystemversion:)
url: https://developer.apple.com/documentation/healthkit/hksourcerevision/init(source:version:producttype:operatingsystemversion:)
kind: init
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# init(source:version:productType:operatingSystemVersion:)

*Initializer*

Initializes a new source revision object with the provided source, version, product type, and operating system.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
init(source: HKSource, version: String?, productType: String?, operatingSystemVersion: OperatingSystemVersion)
```

## Parameters

- `source`: The source for a sample.
- `version`: A string that uniquely identifies the source’s version.
- `productType`: A string that identifies the device used to save the sample.
- `operatingSystemVersion`: A string that identifies the operating system used to save the sample.

## Return Value

A newly initialized source revision object.

## Discussion

Use this method to create source revisions for use in queries. For more information, see [`HKPredicateKeyPathSourceRevision`](../hkpredicatekeypathsourcerevision.md).

## See Also

### Related Documentation

- [`HKSourceRevisionAnyVersion`](../hksourcerevisionanyversion.md) — A constant that matches any version.
- [`HKSourceRevisionAnyProductType`](../hksourcerevisionanyproducttype.md) — A constant that matches any product type.
- [`HKSourceRevisionAnyOperatingSystem`](../hksourcerevisionanyoperatingsystem.md) — A constant that matches any operating system.

### Creating Source Revision Objects

- [`init(source:version:)`](init(source_version_)~83a1f1.md) — Initializes a new source revision object with the provided source and version information.
