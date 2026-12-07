---
title: "init(exporter:)"
path: /documentation/cloudkit/cksharetransferrepresentation/init(exporter:)
url: https://developer.apple.com/documentation/cloudkit/cksharetransferrepresentation/init(exporter:)
kind: init
module: CloudKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS"
---

# init(exporter:)

*Initializer*

Creates and initializes a transfer representation.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS

```swift
init(exporter: @escaping @Sendable (Item) throws -> CKShareTransferRepresentation<Item>.ExportedShare)
```

## Parameters

- `exporter`: A closure that provides a [`CKShareTransferRepresentation.ExportedShare`](exportedshare.md) representation of the specified `Item`.

## Return Value

A [`CKShareTransferRepresentation.ExportedShare`](exportedshare.md).
