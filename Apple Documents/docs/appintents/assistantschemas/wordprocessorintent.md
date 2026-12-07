---
title: "AssistantSchemas.WordProcessorIntent"
path: /documentation/appintents/assistantschemas/wordprocessorintent
url: https://developer.apple.com/documentation/appintents/assistantschemas/wordprocessorintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.WordProcessorIntent

*Protocol*

Assistant schema conformance for app intents that offer word processing functionality.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol WordProcessorIntent : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`addAudioToPage`](wordprocessorintent/addaudiotopage.md) — The app intent conforms to the schema for adding audio to a page in a text document. *(deprecated)*
- [`addImageToPage`](wordprocessorintent/addimagetopage.md) — The app intent conforms to the schema for adding an image to a page in a text document. *(deprecated)*
- [`addTextBoxToPage`](wordprocessorintent/addtextboxtopage.md) — The app intent conforms to the schema for adding a text box to a page in a text document. *(deprecated)*
- [`addVideoToPage`](wordprocessorintent/addvideotopage.md) — The app intent conforms to the schema for adding a video to a page in a text document. *(deprecated)*
- [`addWebVideoToPage`](wordprocessorintent/addwebvideotopage.md) — The app intent conforms to the schema for adding a web video to a page in a text document. *(deprecated)*
- [`create`](wordprocessorintent/create.md) — The app intent conforms to the schema for creating a text document. *(deprecated)*
- [`createPage`](wordprocessorintent/createpage.md) — The app intent conforms to the schema for creating a page in a text document. *(deprecated)*
- [`open`](wordprocessorintent/open.md) — The app intent conforms to the schema for opening a text document. *(deprecated)*
- [`openPage`](wordprocessorintent/openpage.md) — The app intent conforms to the schema for opening a page in a text document. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.IntentSchema`](../assistantschema/intentschema.md) *(deprecated)*
- [`AssistantSchemas.IntentSchema`](intentschema.md) *(deprecated)*
