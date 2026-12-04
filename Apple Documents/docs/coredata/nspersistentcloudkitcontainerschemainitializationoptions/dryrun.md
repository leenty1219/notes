---
title: "dryRun"
path: /documentation/coredata/nspersistentcloudkitcontainerschemainitializationoptions/dryrun
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainerschemainitializationoptions/dryrun
kind: property
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# dryRun

*Type Property*

A flag that indicates the container validates the model and generates the records, but doesn’t upload them to CloudKit.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var dryRun: NSPersistentCloudKitContainerSchemaInitializationOptions { get }
```

## Discussion

This option is useful for unit testing to ensure your managed object model is valid for use with CloudKit.

## See Also

### Constants

- [`printSchema`](printschema.md) — Prints the generated records to the console.
