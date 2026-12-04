---
title: "Launch options dictionary keys"
path: /documentation/mapkit/launch-options-dictionary-keys
url: https://developer.apple.com/documentation/mapkit/launch-options-dictionary-keys
kind: collectionGroup
module: MapKit
---

# Launch options dictionary keys

*API Collection*

Launch options to specify when opening map items in the Maps app.

## Overview

You specify these keys in the launch options dictionary for the [`openMaps(with:launchOptions:)`](mkmapitem/openmaps(with_launchoptions_)~cc44ea.md) or [`openInMaps(launchOptions:)`](mkmapitem/openinmaps(launchoptions_)~1a99d2.md) method.

## Topics

### Launch options

- [`MKLaunchOptionsDirectionsModeKey`](mklaunchoptionsdirectionsmodekey.md) — The mode of transportation.
- [`MKLaunchOptionsMapTypeKey`](mklaunchoptionsmaptypekey.md) — The type of map (standard, satellite, or hybrid) to display.
- [`MKLaunchOptionsMapCenterKey`](mklaunchoptionsmapcenterkey.md) — The coordinate value on which to center the map.
- [`MKLaunchOptionsMapSpanKey`](mklaunchoptionsmapspankey.md) — The amount of the map to display.
- [`MKLaunchOptionsShowsTrafficKey`](mklaunchoptionsshowstraffickey.md) — A Boolean value that indicates whether to display traffic information.
- [`MKLaunchOptionsCameraKey`](mklaunchoptionscamerakey.md) — The virtual camera to use for viewing the map.

## See Also

### Opening items at launch time

- [Directions mode values](directions-mode-values.md) — Strings that represent the possible values of the launch options direction mode key.
