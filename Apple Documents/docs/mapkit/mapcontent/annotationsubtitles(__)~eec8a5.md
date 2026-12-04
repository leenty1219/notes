---
title: "annotationSubtitles(_:)"
path: /documentation/mapkit/mapcontent/annotationsubtitles(_:)
url: https://developer.apple.com/documentation/mapkit/mapcontent/annotationsubtitles(_:)
kind: method
module: MapKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# annotationSubtitles(_:)

*Instance Method*

Sets the visibility of subtitles for markers and annotations.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@MainActor @preconcurrency func annotationSubtitles(_ visibility: Visibility) -> some MapContent

```

## Parameters

- `visibility`: One of the `Visibility` settings. The default is [`Visibility.automatic`](../../swiftui/visibility/automatic.md), which results in the subtitle being visible only when the annotation is in a selected state.

## Return Value

Returns [`MapContent`](../mapcontent.md) whose subtitles have the visibility setting you specified.

## See Also

### Setting the visibility of the title and subtitle

- [`annotationTitles(_:)`](annotationtitles(__)~71021f.md) — Sets the visibility of titles for markers and annotations.
