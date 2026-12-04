---
title: "CKShareTransferRepresentation.ExportedShare"
path: /documentation/cloudkit/cksharetransferrepresentation/exportedshare
url: https://developer.apple.com/documentation/cloudkit/cksharetransferrepresentation/exportedshare
kind: struct
module: CloudKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS"
---

# CKShareTransferRepresentation.ExportedShare

*Structure*

An intermediate structure that returns an existing share or prepares a new one if it doesn’t exist.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS

```swift
struct ExportedShare
```

## Topics

### Accessing share attributes

- [`transferRepresentation`](exportedshare/transferrepresentation.md) — The representation the system uses to import and export the item.

### Preparing an exported share

- [`existing(_:container:allowedSharingOptions:)`](exportedshare/existing(__container_allowedsharingoptions_)~bca036.md) — Allows the user to view or make modifications to the share settings.
- [`prepareShare(container:allowedSharingOptions:preparationHandler:)`](exportedshare/prepareshare(container_allowedsharingoptions_preparationhandler_)~51d92a.md) — Creates a share when the system calls the specified handler.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Transferable`](../../coretransferable/transferable.md) — A protocol that describes how a type interacts with transport APIs such as drag and drop or copy and paste.

## See Also

### Accessing transfer representation attributes

- [`body`](body.md) — The transfer representation for the share item.
