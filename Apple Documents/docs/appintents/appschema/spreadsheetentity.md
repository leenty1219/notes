---
title: "AppSchema.SpreadsheetEntity"
path: /documentation/appintents/appschema/spreadsheetentity
url: https://developer.apple.com/documentation/appintents/appschema/spreadsheetentity
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.SpreadsheetEntity

*Protocol*

Identifies entity schemas in the spreadsheet domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol SpreadsheetEntity : AppSchema.Kind
```

## Topics

### Instance Properties

- [`document`](spreadsheetentity/document.md) — An entity schema for a document.
- [`sheet`](spreadsheetentity/sheet.md) — An entity schema for a sheet.
- [`template`](spreadsheetentity/template.md) — An entity schema for a template.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Entity`](entity.md)

## See Also

### Content and parameter types

- [`document`](spreadsheetentity/document.md) — An entity schema for a document.
- [`sheet`](spreadsheetentity/sheet.md) — An entity schema for a sheet.
- [`template`](spreadsheetentity/template.md) — An entity schema for a template.
