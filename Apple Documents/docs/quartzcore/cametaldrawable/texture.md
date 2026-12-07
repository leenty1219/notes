---
title: "texture"
path: /documentation/quartzcore/cametaldrawable/texture
url: https://developer.apple.com/documentation/quartzcore/cametaldrawable/texture
kind: property
module: Core Animation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS, visionOS 1.0+"
---

# texture

*Instance Property*

A Metal texture object that contains the drawable’s contents.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS, visionOS 1.0+

```swift
var texture: any MTLTexture { get }
```

## Discussion

Use this object to configure a [`MTLRenderPipelineColorAttachmentDescriptor`](../../metal/mtlrenderpipelinecolorattachmentdescriptor.md) object to render to the drawable object.
