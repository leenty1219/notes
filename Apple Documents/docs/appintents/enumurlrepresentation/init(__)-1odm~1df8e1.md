---
title: "init(_:)"
path: /documentation/appintents/enumurlrepresentation/init(_:)-1odm
url: https://developer.apple.com/documentation/appintents/enumurlrepresentation/init(_:)-1odm
kind: init
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(_:)

*Initializer*

Creates a URL representation for an app enum using the provided dictionary.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
init(_ urlRepresentations: [Enum : EnumURLRepresentation<Enum>.EnumSingleURLRepresentation])
```

## Parameters

- `urlRepresentations`: A dictionary of enum values and strings. Use this dictionary to map different strings to each case of the enumeration.

## Discussion

Use this initializer when the URLs for each case differ significantly.
