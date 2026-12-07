---
title: "AppSchema.PresentationIntent"
path: /documentation/appintents/appschema/presentationintent
url: https://developer.apple.com/documentation/appintents/appschema/presentationintent
kind: protocol
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# AppSchema.PresentationIntent

*Protocol*

Identifies intent schemas in the presentation domain.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
protocol PresentationIntent : AppSchema.Kind
```

## Topics

### Instance Properties

- [`addAudioToSlide`](presentationintent/addaudiotoslide.md) — An intent schema that adds an audio clip to a slide.
- [`addCommentToSlide`](presentationintent/addcommenttoslide.md) — An intent schema that adds a comment to a slide.
- [`addImageToSlide`](presentationintent/addimagetoslide.md) — An intent schema that adds an image to a slide.
- [`addTextBoxToSlide`](presentationintent/addtextboxtoslide.md) — An intent schema that adds a text box to a slide.
- [`addVideoToSlide`](presentationintent/addvideotoslide.md) — An intent schema that adds a video to a slide.
- [`addWebVideoToSlide`](presentationintent/addwebvideotoslide.md) — An intent schema that adds a web video to a slide.
- [`create`](presentationintent/create.md) — An intent schema that opens the app for composing a new presentation.
- [`createSlide`](presentationintent/createslide.md) — An intent schema that creates a new slide in a presentation document.
- [`deleteSlide`](presentationintent/deleteslide.md) — An intent schema that deletes slides in a presentation.
- [`open`](presentationintent/open.md) — An intent schema that opens the app into an existing presentation.
- [`openSlide`](presentationintent/openslide.md) — An intent schema that opens a slide.
- [`setSlideTitle`](presentationintent/setslidetitle.md) — An intent schema that sets the title of the slide.
- [`startPlayback`](presentationintent/startplayback.md) — An intent schema that plays the presentation from the start or selected slide.
- [`stopPlayback`](presentationintent/stopplayback.md) — An intent schema that stops the currently playing presentation.
- [`update`](presentationintent/update.md) — An intent schema that renames an existing presentation.

## Relationships

### Inherits From

- [`AppSchema.Kind`](kind.md)

### Conforming Types

- [`AppSchema.Intent`](intent.md)

## See Also

### Actions

- [`addAudioToSlide`](presentationintent/addaudiotoslide.md) — An intent schema that adds an audio clip to a slide.
- [`addCommentToSlide`](presentationintent/addcommenttoslide.md) — An intent schema that adds a comment to a slide.
- [`addImageToSlide`](presentationintent/addimagetoslide.md) — An intent schema that adds an image to a slide.
- [`addTextBoxToSlide`](presentationintent/addtextboxtoslide.md) — An intent schema that adds a text box to a slide.
- [`addWebVideoToSlide`](presentationintent/addwebvideotoslide.md) — An intent schema that adds a web video to a slide.
- [`create`](presentationintent/create.md) — An intent schema that opens the app for composing a new presentation.
- [`createSlide`](presentationintent/createslide.md) — An intent schema that creates a new slide in a presentation document.
- [`deleteSlide`](presentationintent/deleteslide.md) — An intent schema that deletes slides in a presentation.
- [`open`](presentationintent/open.md) — An intent schema that opens the app into an existing presentation.
- [`openSlide`](presentationintent/openslide.md) — An intent schema that opens a slide.
- [`setSlideTitle`](presentationintent/setslidetitle.md) — An intent schema that sets the title of the slide.
- [`startPlayback`](presentationintent/startplayback.md) — An intent schema that plays the presentation from the start or selected slide.
- [`stopPlayback`](presentationintent/stopplayback.md) — An intent schema that stops the currently playing presentation.
- [`update`](presentationintent/update.md) — An intent schema that renames an existing presentation.
