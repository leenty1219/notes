---
title: "SpotlightSearchTool.Configuration"
path: /documentation/corespotlight/spotlightsearchtool/configuration-swift.struct
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/configuration-swift.struct
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SpotlightSearchTool.Configuration

*Structure*

The configuration data to use when creating a Spotlight search tool.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct Configuration
```

## Mentioned in

- [Making your indexed content available to Foundation Models](../making-your-indexed-content-available-to-foundation-models.md)

## Overview

Use this structure to specify the data sources, guidance, and options for [`SpotlightSearchTool`](../spotlightsearchtool.md) to use when performing searches. Create an instance of this structure as part of the setup of the search tool, and configure it with the information you want. For more information about configuring the search tool, see [Making your indexed content available to Foundation Models](../making-your-indexed-content-available-to-foundation-models.md).

## Topics

### Configuring the search sources

- [`sources`](configuration-swift.struct/sources.md) — The data sources and options to use during a search.

### Resolving contacts

- [`contactResolver`](configuration-swift.struct/contactresolver.md) — A custom type you use to identify the owner of your app’s data.

### Customizing the output

- [`guide`](configuration-swift.struct/guide.md) — Options you use to guide the search process that the tool uses to retrieve results.
- [`customStages`](configuration-swift.struct/customstages.md) — Custom pipeline stages you use to help the Spotlight search tool generate results.

### Initializers

- [`init(sources:guide:contactResolver:customStages:maximumResponseSize:)`](configuration-swift.struct/init(sources_guide_contactresolver_customstages_maximumresponsesize_)~8d180c.md)

### Instance Properties

- [`maximumResponseSize`](configuration-swift.struct/maximumresponsesize.md) — The maximum number of UTF-8 characters of rendered tool output the search tool sends back to the model on a single call.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Tool configuration

- [`SpotlightSearchTool`](../spotlightsearchtool.md) — A tool you use to make your app’s custom data available to Foundation Models.
