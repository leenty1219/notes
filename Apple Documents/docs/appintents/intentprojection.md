---
title: "IntentProjection"
path: /documentation/appintents/intentprojection
url: https://developer.apple.com/documentation/appintents/intentprojection
kind: class
module: App Intents
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# IntentProjection

*Class*

Projections for an app intent that returns non-optional values for parameters.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
@dynamicMemberLookup final class IntentProjection<Intent> where Intent : AppIntent
```

## Overview

Use an `IntentProjection` to create an app intent that returns non-optional values for parameters you list using an [`IntentParameterDependency`](intentparameterdependency.md) property wrapper.

## Topics

### Subscripts

- [`subscript(dynamicMember:)`](intentprojection/subscript(dynamicmember_)~d46c0c.md)

## See Also

### Intent-related data

- [`IntentModes`](intentmodes.md) — A set of options you use to configure the runtime behavior of an app intent.
- [`IntentSystemContext`](intentsystemcontext.md) — Contextual information that the system provides while it performs an app intent.
- [`IntentDescription`](intentdescription.md) — The human-readable description and metadata for an app intent.
- [`IntentDialog`](intentdialog.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`IntentDeprecation`](intentdeprecation.md)
