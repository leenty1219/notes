---
title: "setMedia(_:for:)"
path: /documentation/linkpresentation/linkmetadata/setmedia(_:for:)
url: https://developer.apple.com/documentation/linkpresentation/linkmetadata/setmedia(_:for:)
kind: method
module: Link Presentation
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+"
---

# setMedia(_:for:)

*Instance Method*

Sets the media data in the metadata for an attachment.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 26.4+, visionOS 26.4+, watchOS 26.4+

```swift
nonisolated mutating func setMedia(_ media: some Transferable, for attachment: LinkMetadata.Attachment)
```

## Parameters

- `media`: The value to use for the media that corresponds to the specified attachment.
- `attachment`: The kind of attachment to modify, such as `.image`, `.icon`, and `.video`.

## Discussion

For example, a custom image can be set on some metadata:

```swift
metadata.setMedia(myImage, for: .image)
```
