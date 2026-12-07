---
title: "addWebVideoToSheet"
path: /documentation/appintents/appschema/spreadsheetintent/addwebvideotosheet
url: https://developer.apple.com/documentation/appintents/appschema/spreadsheetintent/addwebvideotosheet
kind: property
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# addWebVideoToSheet

*Instance Property*

An intent schema that adds a web video to a sheet.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
var addWebVideoToSheet: some AppSchemaIntent { get }
```

## Discussion

To make your app’s actions available to Apple Intelligence, conform your [`AppIntent`](../../appintent.md) to a schema that describes your action to the system. If your app’s functionality aligns with the `spreadsheet` domain and one of your app’s actions matches the `addWebVideoToSheet` schema, you can generate the properties and protocol conformance the schema requires for your intent implementation with the `@AppIntent( .spreadsheet.addWebVideoToSheet)` Swift macro. To make your app work with Siri, see [Apple Intelligence and Siri AI](../../apple-intelligence-and-siri-ai.md).

The following example shows an intent that conforms to the `addWebVideoToSheet` schema:

```swift
@AppIntent(schema: .spreadsheet.addWebVideoToSheet)
struct AddWebVideoToSheetIntent {
    var url: URL
    var target: <#SheetEntity#>

    func perform() async throws -> some IntentResult {
        <#code#>
    }
}
```

The schema supports the following system experiences:

- Shortcuts

For more information about the App Intents framework and the experiences it supports, see [Getting started with the App Intents framework](../../getting-started-with-the-app-intents-framework.md).

## See Also

### Actions

- [`addAudioToSheet`](addaudiotosheet.md) — An intent schema that adds an audio clip to a sheet.
- [`addCommentToSheet`](addcommenttosheet.md) — An intent schema that adds a comment to a sheet.
- [`addImageToSheet`](addimagetosheet.md) — An intent schema that adds an image to a sheet.
- [`addTextBoxToSheet`](addtextboxtosheet.md) — An intent schema that adds text to a sheet.
- [`addVideoToSheet`](addvideotosheet.md) — An intent schema that adds a video to a sheet.
- [`create`](create.md) — An intent schema that opens the app for composing a new spreadsheet.
- [`createSheet`](createsheet.md) — An intent schema that creates a new sheet in a spreadsheet.
- [`delete`](delete.md) — An intent schema that deletes existing spreadsheets.
- [`deleteSheet`](deletesheet.md) — An intent schema that deletes sheets in a spreadsheet.
- [`open`](open.md) — An intent schema that opens the app into an existing spreadsheet.
- [`openSheet`](opensheet.md) — An intent schema that opens a sheet.
- [`update`](update.md) — An intent schema that renames an existing spreadsheet.
- [`updateSheet`](updatesheet.md) — An intent schema that updates an existing sheet.
- [`AppSchema.SpreadsheetIntent`](../spreadsheetintent.md) — Identifies intent schemas in the spreadsheet domain.
