---
title: "ASCredentialExportManager.ExportOptions"
path: /documentation/authenticationservices/ascredentialexportmanager/exportoptions
url: https://developer.apple.com/documentation/authenticationservices/ascredentialexportmanager/exportoptions
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASCredentialExportManager.ExportOptions

*Structure*

Options that configure the behavior of a credential export operation.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct ExportOptions
```

## Topics

### Working with export options

- [`formatVersion`](exportoptions/formatversion.md) — The version of the Credential Exchange Format standard used by the export manager.

## Relationships

### Conforms To

- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Exporting credentials

- [`requestExport(for:)`](requestexport(for_)~8dcb4c.md) — Begins the export process.
- [`exportCredentials(_:)`](exportcredentials(__)~51b246.md) — Exports the provided credential data.
- [`ASExportedCredentialData`](../asexportedcredentialdata.md) — A container for credential data that your app provides to an exporter or receives from an importer.
