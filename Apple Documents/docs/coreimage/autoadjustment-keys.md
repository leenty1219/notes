---
title: "Autoadjustment Keys"
path: /documentation/coreimage/autoadjustment-keys
url: https://developer.apple.com/documentation/coreimage/autoadjustment-keys
kind: collectionGroup
module: Core Image
---

# Autoadjustment Keys

*API Collection*

Constants used as keys in the options dictionary for the [`autoAdjustmentFilters(options:)`](ciimage/autoadjustmentfilters(options_)~5080ce.md) method.

## Topics

### Constants

- [`enhance`](ciimageautoadjustmentoption/enhance.md) — A key used to specify whether to return enhancement filters.
- [`redEye`](ciimageautoadjustmentoption/redeye.md) — A key used to specify whether to return a red eye filter.
- [`features`](ciimageautoadjustmentoption/features.md) — A key used to specify an array of features that you want to apply enhancement and red eye filters to.
- [`crop`](ciimageautoadjustmentoption/crop.md) — A key used to specify whether to return a filter that crops the image to focus on detected features.
- [`level`](ciimageautoadjustmentoption/level.md) — A key used to specify whether to return a filter that rotates the image to keep a level perspective.

## See Also

### Getting Autoadjustment Filters

- [`autoAdjustmentFilters()`](ciimage/autoadjustmentfilters().md) — Returns all possible automatically selected and configured filters for adjusting the image.
- [`autoAdjustmentFilters(options:)`](ciimage/autoadjustmentfilters(options_)~5080ce.md) — Returns a subset of automatically selected and configured filters for adjusting the image.
