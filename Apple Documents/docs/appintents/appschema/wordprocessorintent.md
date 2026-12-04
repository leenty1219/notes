---
title: "AppSchema.WordProcessorIntent"
path: /documentation/appintents/appschema/wordprocessorintent
url: https://developer.apple.com/documentation/appintents/appschema/wordprocessorintent
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.WordProcessorIntent

*Protocol*

Identifies intent schemas in the word processor domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol WordProcessorIntent : AppSchema.Kind
```

## Topics

### Instance Properties

- [`addAudioToPage`](wordprocessorintent/addaudiotopage.md) — An intent schema that adds an audio clip to a page.
- [`addImageToPage`](wordprocessorintent/addimagetopage.md) — An intent schema that adds an image to a page.
- [`addTextBoxToPage`](wordprocessorintent/addtextboxtopage.md) — An intent schema that adds a textbox to a page.
- [`addVideoToPage`](wordprocessorintent/addvideotopage.md) — An intent schema that adds a video to a page.
- [`addWebVideoToPage`](wordprocessorintent/addwebvideotopage.md) — An intent schema that adds a web video to a page.
- [`create`](wordprocessorintent/create.md) — An intent schema that opens the app for composing a new text document.
- [`createPage`](wordprocessorintent/createpage.md) — An intent schema that creates a new page in an editor document.
- [`open`](wordprocessorintent/open.md) — An intent schema that opens the app to an editor.
- [`openPage`](wordprocessorintent/openpage.md) — An intent schema that opens an editor document page.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Intent`](intent.md)

## See Also

### Actions

- [`addAudioToPage`](wordprocessorintent/addaudiotopage.md) — An intent schema that adds an audio clip to a page.
- [`addImageToPage`](wordprocessorintent/addimagetopage.md) — An intent schema that adds an image to a page.
- [`addTextBoxToPage`](wordprocessorintent/addtextboxtopage.md) — An intent schema that adds a textbox to a page.
- [`addVideoToPage`](wordprocessorintent/addvideotopage.md) — An intent schema that adds a video to a page.
- [`addWebVideoToPage`](wordprocessorintent/addwebvideotopage.md) — An intent schema that adds a web video to a page.
- [`create`](wordprocessorintent/create.md) — An intent schema that opens the app for composing a new text document.
- [`createPage`](wordprocessorintent/createpage.md) — An intent schema that creates a new page in an editor document.
- [`open`](wordprocessorintent/open.md) — An intent schema that opens the app to an editor.
- [`openPage`](wordprocessorintent/openpage.md) — An intent schema that opens an editor document page.
