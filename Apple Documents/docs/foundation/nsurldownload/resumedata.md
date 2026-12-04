---
title: "resumeData"
path: /documentation/foundation/nsurldownload/resumedata
url: https://developer.apple.com/documentation/foundation/nsurldownload/resumedata
kind: property
module: Foundation
platforms: "macOS 10.2+"
---

# resumeData

*Instance Property*

Returns the resume data for a download that is not yet complete.

**Availability:** macOS 10.2+

```swift
var resumeData: Data? { get }
```

## Return Value

The resume data for a download that is not yet complete. This data represents the necessary state information that an `NSURLDownload` object needs to resume a download. The resume data can later be used when initializing a download with [`init(resumeData:delegate:path:)`](init(resumedata_delegate_path_)~a8e1d3.md). Returns `nil` if the download is not able to be resumed.

## Discussion

Resume data is returned only if both the protocol and the server support resuming. For details on how to resume a connection, see the documentation for [`init(resumeData:delegate:path:)`](init(resumedata_delegate_path_)~a8e1d3.md).

## See Also

### Resuming partial downloads

- [`canResumeDownloadDecoded(withEncodingMIMEType:)`](canresumedownloaddecoded(withencodingmimetype_)~d6b00a.md) — Returns whether a URL download object can resume a download that was decoded with the specified MIME type.
- [`init(resumeData:delegate:path:)`](init(resumedata_delegate_path_)~a8e1d3.md) — Returns an initialized NSURLDownload object that will resume downloading the specified data to the specified file and begins the download. *(deprecated)*
- [`deletesFileUponFailure`](deletesfileuponfailure.md) — Returns whether the receiver deletes partially downloaded files when a download stops prematurely.
