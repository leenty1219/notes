---
title: "inputGroups"
path: /documentation/avfoundation/avassetwriter/inputgroups
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/inputgroups
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# inputGroups

*Instance Property*

The input groups an asset writer contains.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var inputGroups: [AVAssetWriterInputGroup] { get }
```

## Discussion

Add input groups to the asset writer using its [`add(_:)`](add(__)-3san4~288ce6.md) method.

## See Also

### Configuring input groups

- [`canAdd(_:)`](canadd(__)-8s1oh~ee3732.md) — Determines whether the asset writer supports adding the input group.
- [`add(_:)`](add(__)-3san4~288ce6.md) — Adds an input group to an asset writer.
