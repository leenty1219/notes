---
title: "Component Wrapping Options"
path: /documentation/corefoundation/1533520-component-wrapping-options
url: https://developer.apple.com/documentation/corefoundation/1533520-component-wrapping-options
kind: collectionGroup
module: Core Foundation
---

# Component Wrapping Options

*API Collection*

The wrapping option specifies overflow behavior for calendar components in calendrical calculations

## Overview

The wrapping option specifies overflow behavior for calendar components in calendrical calculations—see [`CFCalendarAddComponents`](cfcalendaraddcomponents.md) and [`CFCalendarGetComponentDifference`](cfcalendargetcomponentdifference.md).

## Topics

### Constants

- [`kCFCalendarComponentsWrap`](kcfcalendarcomponentswrap.md) — Specifies that the components specified for calendar components should be incremented and wrap around to zero/one on overflow, but should not cause higher units to be incremented.

## See Also

### Constants

- [`CFCalendarUnit`](cfcalendarunit.md) — CFCalendarUnit constants are used to specify calendrical units, such as day or month, in various calendar calculations.
