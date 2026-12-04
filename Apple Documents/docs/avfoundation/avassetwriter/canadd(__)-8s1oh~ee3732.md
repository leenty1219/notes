---
title: "canAdd(_:)"
path: /documentation/avfoundation/avassetwriter/canadd(_:)-8s1oh
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/canadd(_:)-8s1oh
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# canAdd(_:)

*Instance Method*

Determines whether the asset writer supports adding the input group.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
func canAdd(_ inputGroup: AVAssetWriterInputGroup) -> Bool
```

## Parameters

- `inputGroup`: The asset writer input group to add.

## Return Value

[`true`](../../swift/true.md) if you can add the input group to the asset writer; otherwise [`false`](../../swift/false.md).

## Discussion

This method returns [`false`](../../swift/false.md) if the asset writer’s output file type doesn’t support mutually exclusive relationships among tracks, or if the input group contains inputs with media types that you can’t relate.

## See Also

### Configuring input groups

- [`inputGroups`](inputgroups.md) — The input groups an asset writer contains.
- [`add(_:)`](add(__)-3san4~288ce6.md) — Adds an input group to an asset writer.
