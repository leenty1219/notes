---
title: "AssistantSchemas.SpreadsheetEntity"
path: /documentation/appintents/assistantschemas/spreadsheetentity
url: https://developer.apple.com/documentation/appintents/assistantschemas/spreadsheetentity
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.SpreadsheetEntity

*Protocol*

Assistant schema conformance for app entities that describe spreadsheet data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol SpreadsheetEntity : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`document`](spreadsheetentity/document.md) — The app entity describes a spreadsheet. *(deprecated)*
- [`sheet`](spreadsheetentity/sheet.md) — The app entity describes a sheet in a spreadsheet. *(deprecated)*
- [`template`](spreadsheetentity/template.md) — The app entity describes a template for a spreadsheet. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.EntitySchema`](../assistantschema/entityschema.md) *(deprecated)*
- [`AssistantSchemas.EntitySchema`](entityschema.md) *(deprecated)*
