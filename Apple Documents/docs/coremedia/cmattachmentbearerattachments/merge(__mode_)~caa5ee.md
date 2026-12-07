---
title: "merge(_:mode:)"
path: /documentation/coremedia/cmattachmentbearerattachments/merge(_:mode:)
url: https://developer.apple.com/documentation/coremedia/cmattachmentbearerattachments/merge(_:mode:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# merge(_:mode:)

*Instance Method*

Sets a collection of attachments on the object.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func merge(_ attachments: [String : Any], mode: CMAttachmentBearerAttachments.Mode)
```

## Parameters

- `attachments`: The attachments to set on this object.
- `mode`: The mode with which to add the attachments.

## See Also

### Managing Attachments

- [`CMAttachmentBearerAttachments.Mode`](mode.md) — An enumeration that defines the available attachment modes.
- [`removeAll()`](removeall().md) — Removes all attachments from this object.
