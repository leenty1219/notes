---
title: "CTFontDescriptorMatchingState.stalled"
path: /documentation/coretext/ctfontdescriptormatchingstate/stalled
url: https://developer.apple.com/documentation/coretext/ctfontdescriptormatchingstate/stalled
kind: case
module: Core Text
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CTFontDescriptorMatchingState.stalled

*Case*

A state that indicates that matching is stalled, such as while waiting for a server response.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case stalled
```

## See Also

### Constants

- [`CTFontDescriptorMatchingState.didBegin`](didbegin.md) — A state that indicates matching is about to begin.
- [`CTFontDescriptorMatchingState.didFinish`](didfinish.md) — A state that indicates matching is done.
- [`CTFontDescriptorMatchingState.willBeginQuerying`](willbeginquerying.md) — A state that indicates communication with the server is about to begin.
- [`CTFontDescriptorMatchingState.willBeginDownloading`](willbegindownloading.md) — A state that indicates downloading is about to begin.
- [`CTFontDescriptorMatchingState.downloading`](downloading.md) — A state that indicates downloading is in progress.
- [`CTFontDescriptorMatchingState.didFinishDownloading`](didfinishdownloading.md) — A state that indicates downloading is done.
- [`CTFontDescriptorMatchingState.didMatch`](didmatch.md) — A state that indicates the font descriptor match is successful.
- [`CTFontDescriptorMatchingState.didFailWithError`](didfailwitherror.md) — A state that indicates an error.
