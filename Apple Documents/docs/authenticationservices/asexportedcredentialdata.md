---
title: "ASExportedCredentialData"
path: /documentation/authenticationservices/asexportedcredentialdata
url: https://developer.apple.com/documentation/authenticationservices/asexportedcredentialdata
kind: struct
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# ASExportedCredentialData

*Structure*

A container for credential data that your app provides to an exporter or receives from an importer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct ASExportedCredentialData
```

## Overview

This type is a wrapper object for multiple [`ASImportableAccount`](asimportableaccount.md) objects.

## Topics

### Accessing accounts

- [`accounts`](asexportedcredentialdata/accounts.md) — An array of importable accounts.
- [`ASImportableAccount`](asimportableaccount.md) — An account for use in importing and exporting credentials.

### Initializers

- [`init(accounts:formatVersion:exporterRelyingPartyIdentifier:exporterDisplayName:timestamp:)`](asexportedcredentialdata/init(accounts_formatversion_exporterrelyingpartyidentifier_exporterdisplayname_timestamp_)~fbbe6d.md)

### Instance Properties

- [`exporterDisplayName`](asexportedcredentialdata/exporterdisplayname.md)
- [`exporterRelyingPartyIdentifier`](asexportedcredentialdata/exporterrelyingpartyidentifier.md)
- [`formatVersion`](asexportedcredentialdata/formatversion-swift.property.md)
- [`timestamp`](asexportedcredentialdata/timestamp.md)

### Enumerations

- [`ASExportedCredentialData.FormatVersion`](asexportedcredentialdata/formatversion-swift.enum.md) — The Credential Exchange Format version for `ASExportedCredentialData`.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Exporting credentials

- [`requestExport(for:)`](ascredentialexportmanager/requestexport(for_)~8dcb4c.md) — Begins the export process.
- [`ASCredentialExportManager.ExportOptions`](ascredentialexportmanager/exportoptions.md) — Options that configure the behavior of a credential export operation.
- [`exportCredentials(_:)`](ascredentialexportmanager/exportcredentials(__)~51b246.md) — Exports the provided credential data.
