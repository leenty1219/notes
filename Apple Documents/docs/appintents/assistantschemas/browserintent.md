---
title: "AssistantSchemas.BrowserIntent"
path: /documentation/appintents/assistantschemas/browserintent
url: https://developer.apple.com/documentation/appintents/assistantschemas/browserintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.BrowserIntent

*Protocol*

Assistant schema conformance for app intents that offer web browsing functionality.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol BrowserIntent : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`bookmarkTab`](browserintent/bookmarktab.md) — The app intent conforms to the schema for creating a new bookmark for a browser tab. *(deprecated)*
- [`bookmarkURL`](browserintent/bookmarkurl.md) — The app intent conforms to the schema for creating a bookmark for a URL. *(deprecated)*
- [`clearHistory`](browserintent/clearhistory.md) — The app intent conforms to the schema for clearing the browser history. *(deprecated)*
- [`closeTabs`](browserintent/closetabs.md) — The app intent conforms to the schema for closing a browser tab. *(deprecated)*
- [`closeWindows`](browserintent/closewindows.md) — The app intent conforms to the schema for closing one or more browser windows. *(deprecated)*
- [`createTab`](browserintent/createtab.md) — The app intent conforms to the schema for creating a browser tab. *(deprecated)*
- [`createWindow`](browserintent/createwindow.md) — The app intent conforms to the schema for creating a new browser window. *(deprecated)*
- [`deleteBookmarks`](browserintent/deletebookmarks.md) — The app intent conforms to the schema for deleting a bookmark. *(deprecated)*
- [`findOnPage`](browserintent/findonpage.md) — The app intent conforms to the schema for finding text on a web page. *(deprecated)*
- [`openBookmark`](browserintent/openbookmark.md) — The app intent conforms to the Assistant schema for opening a bookmarked URL. *(deprecated)*
- [`openURLInTab`](browserintent/openurlintab.md) — The app intent conforms to the Assistant schema for loading a URL in a browser tab. *(deprecated)*
- [`search`](browserintent/search.md) — The app intent conforms to the Assistant schema for performing a web search. *(deprecated)*
- [`switchTab`](browserintent/switchtab.md) — The app intent conforms to the schema for switching to a specific tab. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.IntentSchema`](../assistantschema/intentschema.md) *(deprecated)*
- [`AssistantSchemas.IntentSchema`](intentschema.md) *(deprecated)*
