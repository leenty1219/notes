---
title: "annotationTitles(_:)"
path: /documentation/mapkit/mapcontent/annotationtitles(_:)
url: https://developer.apple.com/documentation/mapkit/mapcontent/annotationtitles(_:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# annotationTitles(_:)

*Instance Method*

Sets the visibility of titles for markers and annotations.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency func annotationTitles(_ visibility: Visibility) -> some MapContent

```

## Parameters

- `visibility`: One of the [`Visibility`](../../swiftui/visibility.md) settings. The default is [`Visibility.automatic`](../../swiftui/visibility/automatic.md) visibility, that results in the title always being visible.

## Return Value

Returns [`MapContent`](../mapcontent.md) whose titles have the visibility setting you specified.

## See Also

### Setting the visibility of the title and subtitle

- [`annotationSubtitles(_:)`](annotationsubtitles(__)~eec8a5.md) — Sets the visibility of subtitles for markers and annotations.
