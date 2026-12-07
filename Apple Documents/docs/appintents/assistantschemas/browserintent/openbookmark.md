---
title: "openBookmark"
path: /documentation/appintents/assistantschemas/browserintent/openbookmark
url: https://developer.apple.com/documentation/appintents/assistantschemas/browserintent/openbookmark
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# openBookmark

*Instance Property*

The app intent conforms to the Assistant schema for opening a bookmarked URL.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var openBookmark: some AssistantSchemas.Intent { get }
```

## Overview

Use Swift macros that generate additional properties and add protocol conformance for your app intent implementation. The following example shows an app intent that conforms to the `.browser.openBookmark` schema:

```swift
@AppIntent(schema: .browser.openBookmark)
struct OpenBookmarkIntent: OpenIntent {
    @Parameter
    var tab: TabEntity?

    @Parameter
    var target: BookmarkEntity

    func perform() async throws -> some IntentResult {
        .result()
    }
}
```
