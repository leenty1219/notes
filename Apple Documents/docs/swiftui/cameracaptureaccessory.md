---
title: "CameraCaptureAccessory"
path: /documentation/swiftui/cameracaptureaccessory
url: https://developer.apple.com/documentation/swiftui/cameracaptureaccessory
kind: struct
module: SwiftUI
platforms: "iOS 27.1+, iPadOS 27.1+"
---

# CameraCaptureAccessory

*Structure*

A scene accessory that presents content during camera capture.

**Availability:** iOS 27.1+, iPadOS 27.1+

```swift
nonisolated struct CameraCaptureAccessory<Content> where Content : View
```

## Overview

The accessory may be presented while the app is in the foreground and has an active camera capture session. The system determines whether and where to present it. Unlike [`ExternalNonInteractiveAccessory`](externalnoninteractiveaccessory.md), the content can be interactive.

For example, you can present a teleprompter that the person being captured can read while looking toward the camera:

```swift
struct CameraRootView: View {
    @State private var model = TeleprompterModel()

    var body: some View {
        CameraView(model: model)
            .sceneAccessory {
                CameraCaptureAccessory {
                    TeleprompterView(model: model)
                }
            }
    }
}
```

## Topics

### Initializers

- [`init(content:)`](cameracaptureaccessory/init(content_)~f6279a.md) — Creates a scene accessory that presents content during camera capture.
- [`init(isEnabled:content:)`](cameracaptureaccessory/init(isenabled_content_)~687e7f.md) — Creates a scene accessory that presents content during camera capture, with a binding for programmatic enablement.

## Relationships

### Conforms To

- [`SceneAccessoryContent`](sceneaccessorycontent.md) — Conforming types represent items which define content for scene accessories.

## See Also

### Presenting content on an external display

- [`sceneAccessory(content:)`](view/sceneaccessory(content_)~6e3f93.md) — Defines any scene accessories associated with `self`.
- [`SceneAccessoryContent`](sceneaccessorycontent.md) — Conforming types represent items which define content for scene accessories.
- [`ExternalNonInteractiveAccessory`](externalnoninteractiveaccessory.md) — A scene accessory that presents non-interactive content on an external display.
