---
title: "teamData"
path: /documentation/foundation/nsitemprovider/teamdata
url: https://developer.apple.com/documentation/foundation/nsitemprovider/teamdata
kind: property
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+"
---

# teamData

*Instance Property*

The collection of data an app uses to hold private team information during drag and drop.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, visionOS 1.0+

```swift
var teamData: Data? { get set }
```

## See Also

### Configuring the provider

- [`preferredPresentationSize`](preferredpresentationsize.md) — The ideal presentation size of the item.
- [`preferredPresentationStyle`](preferredpresentationstyle-swift.property.md) — The preferred style for presenting the item provider’s data.
- [`NSItemProvider.PreferredPresentationStyle`](preferredpresentationstyle-swift.enum.md) — The presentation styles that determine how a view shows an item provider’s data.
- [`suggestedName`](suggestedname.md) — The filename to use when writing the provided data to a file on disk.
