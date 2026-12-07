---
title: "NSPersistentCloudKitContainerSchemaInitializationOptions"
path: /documentation/coredata/nspersistentcloudkitcontainerschemainitializationoptions
url: https://developer.apple.com/documentation/coredata/nspersistentcloudkitcontainerschemainitializationoptions
kind: struct
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSPersistentCloudKitContainerSchemaInitializationOptions

*Structure*

Options that control the behavior when promoting the container’s schema to CloudKit.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct NSPersistentCloudKitContainerSchemaInitializationOptions
```

## Topics

### Constants

- [`dryRun`](nspersistentcloudkitcontainerschemainitializationoptions/dryrun.md) — A flag that indicates the container validates the model and generates the records, but doesn’t upload them to CloudKit.
- [`printSchema`](nspersistentcloudkitcontainerschemainitializationoptions/printschema.md) — Prints the generated records to the console.

### Initializers

- [`init(rawValue:)`](nspersistentcloudkitcontainerschemainitializationoptions/init(rawvalue_)~856649.md) — Creates the schema initialization options using the specified raw value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Promoting Your Schema

- [`initializeCloudKitSchema(options:)`](nspersistentcloudkitcontainer/initializecloudkitschema(options_)~6931c4.md) — Creates the CloudKit schema for all stores in the container that manage a CloudKit database.
