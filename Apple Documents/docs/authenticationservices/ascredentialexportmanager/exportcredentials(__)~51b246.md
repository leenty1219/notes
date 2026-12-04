---
title: "exportCredentials(_:)"
path: /documentation/authenticationservices/ascredentialexportmanager/exportcredentials(_:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialexportmanager/exportcredentials(_:)
kind: method
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# exportCredentials(_:)

*Instance Method*

Exports the provided credential data.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
func exportCredentials(_ credentialData: ASExportedCredentialData) async throws
```

## Parameters

- `credentialData`: The credential data to export.

## Discussion

After you call the [`requestExport(for:)`](requestexport(for_)~8dcb4c.md) method and collect the credentials to export, pack the credentials into an [`ASExportedCredentialData`](../asexportedcredentialdata.md) object and call this method.

## See Also

### Exporting credentials

- [`requestExport(for:)`](requestexport(for_)~8dcb4c.md) — Begins the export process.
- [`ASCredentialExportManager.ExportOptions`](exportoptions.md) — Options that configure the behavior of a credential export operation.
- [`ASExportedCredentialData`](../asexportedcredentialdata.md) — A container for credential data that your app provides to an exporter or receives from an importer.
