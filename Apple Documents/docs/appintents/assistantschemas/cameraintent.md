---
title: "AssistantSchemas.CameraIntent"
path: /documentation/appintents/assistantschemas/cameraintent
url: https://developer.apple.com/documentation/appintents/assistantschemas/cameraintent
kind: protocol
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AssistantSchemas.CameraIntent

*Protocol*

Assistant schema conformance for app intents that offer camera functionality.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol CameraIntent : AssistantSchemas.Model
```

## Topics

### Instance Properties

- [`openInCaptureMode`](cameraintent/openincapturemode.md) — The app intent conforms to the schema for opening the app’s camera functionality, ready to capture a photo or video. *(deprecated)*
- [`setDevice`](cameraintent/setdevice.md) — The app intent conforms to the schema for choosing a device to capture a photo. *(deprecated)*
- [`startCapture`](cameraintent/startcapture.md) — The app intent conforms to the schema for starting the capture of a photo or video. *(deprecated)*
- [`stopCapture`](cameraintent/stopcapture.md) — The app intent conforms to the schema for stopping the capture of a photo or video. *(deprecated)*
- [`switchDevice`](cameraintent/switchdevice.md) — The app intent conforms to the schema for switching between cameras or devices. *(deprecated)*

## Relationships

### Inherits From

- [`AssistantSchemas.Model`](model.md) *(deprecated)*

### Conforming Types

- [`AssistantSchema.IntentSchema`](../assistantschema/intentschema.md) *(deprecated)*
- [`AssistantSchemas.IntentSchema`](intentschema.md) *(deprecated)*
