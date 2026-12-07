---
title: "openInMaps(launchOptions:)"
path: /documentation/mapkit/mkmapitem/openinmaps(launchoptions:)
url: https://developer.apple.com/documentation/mapkit/mkmapitem/openinmaps(launchoptions:)
kind: method
module: MapKit
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 2.0+"
---

# openInMaps(launchOptions:)

*Instance Method*

Opens the Maps app and displays the map item.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.9+, visionOS 1.0+, watchOS 2.0+

```swift
func openInMaps(launchOptions: [String : Any]? = nil) -> Bool
```

## Parameters

- `launchOptions`: Additional information that the Maps app can use to configure the map display. For example, you can use the launch options to specify the visible map region and the map type. For a list of keys you can put into this dictionary, see [Launch options dictionary keys](../launch-options-dictionary-keys.md).

  This parameter may be `nil`.

## Return Value

[`true`](../../swift/true.md) if the Maps app successfully opens the map item, or [`false`](../../swift/false.md) if there’s an error.

## Discussion

You use this method to pass the map item to the Maps app. If your map item contains descriptive information about the location (such as a name or URL), the Maps app displays that information at the specified coordinate.

If you specify the [`MKLaunchOptionsDirectionsModeKey`](../mklaunchoptionsdirectionsmodekey.md) option in the `launchOptions` dictionary, the Maps app interprets that as an attempt to map from the user’s current location to the location that the map item specifies.

> **Note**
>
>  This is a blocking call and the system suspends interaction with your app until the Maps app finishes launching.

If you don’t include the [`MKLaunchOptionsMapCenterKey`](../mklaunchoptionsmapcenterkey.md) and [`MKLaunchOptionsMapSpanKey`](../mklaunchoptionsmapspankey.md) keys in your `launchOptions` dictionary, the Maps app constructs a region around the map item. It uses that region to set the visible portion of the map.

## See Also

### Launching the Maps app

- [`openMaps(with:launchOptions:)`](openmaps(with_launchoptions_)~cc44ea.md) — Opens the Maps app and displays the specified map items.
- [`openMaps(with:launchOptions:completionHandler:)`](openmaps(with_launchoptions_completionhandler_)~bfcced.md) — Opens the Maps app using the specified map items and options.
- [`openMaps(with:launchOptions:from:completionHandler:)`](openmaps(with_launchoptions_from_completionhandler_)~85b55a.md) — Opens the Maps app from a particular scene using the specified map items and options.
- [`openInMaps(launchOptions:completionHandler:)`](openinmaps(launchoptions_completionhandler_)~5ba306.md) — Opens the Maps app and displays the map item.
- [`openInMaps(launchOptions:from:completionHandler:)`](openinmaps(launchoptions_from_completionhandler_)~cedb49.md) — Opens the Maps app from a particular scene using the specified options.
