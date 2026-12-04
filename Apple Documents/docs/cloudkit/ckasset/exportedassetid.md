---
title: "CKAsset.ExportedAssetID"
path: /documentation/cloudkit/ckasset/exportedassetid
url: https://developer.apple.com/documentation/cloudkit/ckasset/exportedassetid
kind: struct
module: CloudKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CKAsset.ExportedAssetID

*Structure*

An identifier that can be used for creating a server-side copy of a [`CKAsset`](../ckasset.md) that already exists in iCloud, potentially in a different container.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct ExportedAssetID
```

## Overview

An [`CKAsset.ExportedAssetID`](exportedassetid.md) is valid only on the same device where it was created, and it expires after a few days.

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
