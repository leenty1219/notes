---
title: "AssistantSchemas.PresentationIntent"
path: /documentation/appintents/assistantschemas/presentationintent
url: https://developer.apple.com/documentation/appintents/assistantschemas/presentationintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.PresentationIntent

*Protocol*

Assistant schema conformance for app intents that offer presentation functionality.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol PresentationIntent : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`addAudioToSlide`](presentationintent/addaudiotoslide.md) — The app intent conforms to the schema for adding audio to a slide. *(deprecated)*
- [`addCommentToSlide`](presentationintent/addcommenttoslide.md) — The app intent conforms to the schema for adding a comment to a slide. *(deprecated)*
- [`addImageToSlide`](presentationintent/addimagetoslide.md) — The app intent conforms to the schema for adding an image to a slide. *(deprecated)*
- [`addTextBoxToSlide`](presentationintent/addtextboxtoslide.md) — The app intent conforms to the schema for adding a text box to a slide. *(deprecated)*
- [`addVideoToSlide`](presentationintent/addvideotoslide.md) — The app intent conforms to the schema for adding a video to a slide. *(deprecated)*
- [`addWebVideoToSlide`](presentationintent/addwebvideotoslide.md) — The app intent conforms to the schema for adding a video from the internet to a slide. *(deprecated)*
- [`create`](presentationintent/create.md) — The app intent conforms to the schema for creating a presentation. *(deprecated)*
- [`createSlide`](presentationintent/createslide.md) — The app intent conforms to the schema for creating a new slide for a presentation. *(deprecated)*
- [`deleteSlide`](presentationintent/deleteslide.md) — The app intent conforms to the schema for deleting a slide. *(deprecated)*
- [`open`](presentationintent/open.md) — The app intent conforms to the schema for opening a presentation. *(deprecated)*
- [`openSlide`](presentationintent/openslide.md) — The app intent conforms to the schema for opening a slide of a presentation. *(deprecated)*
- [`setSlideTitle`](presentationintent/setslidetitle.md) — The app intent conforms to the schema for setting the title of a slide. *(deprecated)*
- [`startPlayback`](presentationintent/startplayback.md) — The app intent conforms to the schema for starting a presentation. *(deprecated)*
- [`stopPlayback`](presentationintent/stopplayback.md) — The app intent conforms to the schema for stopping a presentation. *(deprecated)*
- [`update`](presentationintent/update.md) — The app intent conforms to the schema for updating the name of a presentation. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.IntentSchema`](../assistantschema/intentschema.md) *(deprecated)*
- [`AssistantSchemas.IntentSchema`](intentschema.md) *(deprecated)*
