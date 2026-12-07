---
title: "updateLineSpacing"
path: /documentation/appintents/assistantschemas/booksintent/updatelinespacing
url: https://developer.apple.com/documentation/appintents/assistantschemas/booksintent/updatelinespacing
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# updateLineSpacing

*Instance Property*

The app intent conforms to the schema for updating the line spacing.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var updateLineSpacing: some AssistantSchemas.Intent { get }
```

## Overview

Use Swift macros that generate additional properties and add protocol conformance for your app intent implementation. The following example shows an app intent that conforms to the `.books.updateLineSpacing` schema:

```swift
@AppIntent(schema: .books.updateLineSpacing)
struct UpdateBookLineSpacingIntent: AppIntent {
    @Parameter
    var target: BookSettingsEntity

    @Parameter
    var changeOperation: BookRelativeLineSpacingChange

    func perform() async throws -> some IntentResult {
        .result()
    }
}
For more information about the `.books` app intent domain,
see <doc:app-schema-domain-books>.
For general information about app intent domains, see <doc:making-actions-and-content-discoverable-by-apple-intelligence>.
```
