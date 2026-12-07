---
title: "SpotlightSearchTool.SearchReply.StageToken"
path: /documentation/corespotlight/spotlightsearchtool/searchreply/stagetoken-swift.struct
url: https://developer.apple.com/documentation/corespotlight/spotlightsearchtool/searchreply/stagetoken-swift.struct
kind: struct
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# SpotlightSearchTool.SearchReply.StageToken

*Structure*

An opaque type you use to identify a single pipeline stage within the Spotlight search tool.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
struct StageToken
```

## Overview

Within a single call to the Spotlight search tool’s [`call(arguments:)`](../../../foundationmodels/tool/call(arguments_)~1b9d6c.md) method, the tool can run one or more pipeline stages to deliver the requested results. Each stage corresponds to a specific task needed to generate the results. For example, one stage might rank the search results based on their relevance. When delivering results to your app, the tool includes a `StageToken` value in the [`SpotlightSearchTool.SearchReply`](../searchreply.md) structure it delivers. You can use the token to associate that data with a particular processing stage of the tool.

## Relationships

### Conforms To

- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the tokens

- [`queryToken`](querytoken-swift.property.md) — An opaque value you use to identify the query that generated the reply.
- [`stageToken`](stagetoken-swift.property.md) — An opaque value you use to identify the pipeline stage that generated the reply.
- [`SpotlightSearchTool.SearchReply.QueryToken`](querytoken-swift.struct.md) — An opaque type you use to identify a single call to the Spotlight search tool.
