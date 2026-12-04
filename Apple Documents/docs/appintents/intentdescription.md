---
title: "IntentDescription"
path: /documentation/appintents/intentdescription
url: https://developer.apple.com/documentation/appintents/intentdescription
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# IntentDescription

*Structure*

The human-readable description and metadata for an app intent.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct IntentDescription
```

## Topics

### Creating a description

- [`init(_:categoryName:searchKeywords:)`](intentdescription/init(__categoryname_searchkeywords_)~47b8a7.md)

### Initializers

- [`init(_:categoryName:searchKeywords:resultValueName:)`](intentdescription/init(__categoryname_searchkeywords_resultvaluename_)~946df1.md)

### Instance Properties

- [`categoryName`](intentdescription/categoryname.md) — The category in which this intent will be grouped into in the Shortcuts editor.
- [`descriptionText`](intentdescription/descriptiontext.md) — A short, localized, human-readable string that describes the intent using sentence case and followed by a period.
- [`resultValueName`](intentdescription/resultvaluename.md) — A name for the result of this intent, which will be displayed in the Shortcuts editor, such as when the output is used as a variable.
- [`searchKeywords`](intentdescription/searchkeywords.md) — A set of keywords which, when searched in the Shortcuts editor, will reveal this intent.

## Relationships

### Conforms To

- [`ExpressibleByExtendedGraphemeClusterLiteral`](../swift/expressiblebyextendedgraphemeclusterliteral.md) — A type that can be initialized with a string literal containing a single extended grapheme cluster.
- [`ExpressibleByStringLiteral`](../swift/expressiblebystringliteral.md) — A type that can be initialized with a string literal.
- [`ExpressibleByUnicodeScalarLiteral`](../swift/expressiblebyunicodescalarliteral.md) — A type that can be initialized with a string literal containing a single Unicode scalar value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Intent-related data

- [`IntentModes`](intentmodes.md) — A set of options you use to configure the runtime behavior of an app intent.
- [`IntentSystemContext`](intentsystemcontext.md) — Contextual information that the system provides while it performs an app intent.
- [`IntentDialog`](intentdialog.md) — The text you want the system to display, or speak, when requesting a value, asking for disambiguation, or confirming an action.
- [`IntentDeprecation`](intentdeprecation.md)
- [`IntentProjection`](intentprojection.md) — Projections for an app intent that returns non-optional values for parameters.
