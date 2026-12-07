---
title: "ExternalNonInteractiveAccessory"
path: /documentation/swiftui/externalnoninteractiveaccessory
url: https://developer.apple.com/documentation/swiftui/externalnoninteractiveaccessory
kind: struct
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+"
---

# ExternalNonInteractiveAccessory

*Structure*

A scene accessory that presents non-interactive content on an external display.

**Availability:** iOS 27.0+, iPadOS 27.0+

```swift
nonisolated struct ExternalNonInteractiveAccessory<Content> where Content : View
```

## Overview

The scene accessory may be presented when an external display is connected to the device, or when the device is connected to an external display via AirPlay.

For example, you can define a scene accessory for previewing a non-interactive presentation, which may be presented when an external display is connected:

```swift
struct RootView: View {
    var document: PresentationDocument

    var body: some View {
        PresentationDocumentView(document: document)
            .sceneAccessory {
                ExternalNonInteractiveAccessory {
                    PresentationPreview(document: document)
                }
            }
    }
}
```

## Topics

### Initializers

- [`init(content:)`](externalnoninteractiveaccessory/init(content_)~f6279a.md) — Creates a scene accessory that presents non-interactive content on an external display.
- [`init(isEnabled:content:)`](externalnoninteractiveaccessory/init(isenabled_content_)~687e7f.md) — Creates a scene accessory that presents non-interactive content on an external display with a binding for programmatic enablement.

## Relationships

### Conforms To

- [`SceneAccessoryContent`](sceneaccessorycontent.md) — Conforming types represent items which define content for scene accessories.

## See Also

### Presenting content on an external display

- [`sceneAccessory(content:)`](view/sceneaccessory(content_)~6e3f93.md) — Defines any scene accessories associated with `self`.
- [`CameraCaptureAccessory`](cameracaptureaccessory.md) — A scene accessory that presents content during camera capture.
- [`SceneAccessoryContent`](sceneaccessorycontent.md) — Conforming types represent items which define content for scene accessories.
