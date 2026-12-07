---
title: "MKLocalSearch.Request"
path: /documentation/mapkit/mklocalsearch/request
url: https://developer.apple.com/documentation/mapkit/mklocalsearch/request
kind: class
module: MapKit
platforms: "iOS 6.1+, iPadOS 6.1+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# MKLocalSearch.Request

*Class*

The parameters to use when searching for points of interest on the map.

**Availability:** iOS 6.1+, iPadOS 6.1+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
class Request
```

## Overview

You create an [`MKLocalSearch.Request`](request.md) object when you want to search for map locations based on a natural language string. For example, if your interface allows the user to type in addresses, place the typed text in this object and pass it to an [`MKLocalSearch`](../mklocalsearch.md) object to begin the search process. When specifying your search strings, include a map region to narrow the search results to the specified geographical area.

When creating an MKLocalSearch.Request object yourself, set the [`naturalLanguageQuery`](request/naturallanguagequery.md) property to an appropriate search string, as in the following example:

**Swift**

```swift
let searchRequest = MKLocalSearch.Request()
searchRequest.naturalLanguageQuery = "coffee"

// Set the region to an associated map view's region.
searchRequest.region = myMapView.region

let search = MKLocalSearch(request: searchRequest)
search.start { (response, error) in
    guard let response = response else {
        // Handle the error.
    }
    
    for item in response.mapItems {
        if let name = item.name,
            let location = item.placemark.location {
            print("\(name): \(location.coordinate.latitude),\(location.coordinate.longitude)")
        }
    }
}
```

**Objective-C**

```objc
MKLocalSearchRequest *searchRequest = [[MKLocalSearchRequest alloc] init];
searchRequest.naturalLanguageQuery = @"coffee";

// Set the region to an associated map view's region.
searchRequest.region = self.myMapView.region;

MKLocalSearch *search = [[MKLocalSearch alloc] initWithRequest:searchRequest];
[search startWithCompletionHandler:^(MKLocalSearchResponse *response, NSError *error) {
    if (response) {
        for (MKMapItem *item in response.mapItems) {
            CLLocationCoordinate2D coordinate = item.placemark.coordinate;
            NSLog(@"%@: %f,%f", item.name, coordinate.latitude, coordinate.longitude);
        }
    } else if (error) {
        // Handle the error.
    }
}];
```

If your app uses an [`MKLocalSearchCompleter`](../mklocalsearchcompleter.md) object to implement autocomplete support for user-supplied search strings, initialize your search request using the search completion that the user selects. In that case, use the [`init(completion:)`](request/init(completion_)~bfa314.md) method instead of the [`init()`](../../objectivec/nsobject-swift.class/init().md) method to initialize your search request object. The completion object automatically provides the value for the [`naturalLanguageQuery`](request/naturallanguagequery.md) property.

## Topics

### Creating a local search request

- [`init()`](request/init().md) — Creates a local search request.
- [`init(completion:)`](request/init(completion_)~bfa314.md) — Creates and returns a search request based on the specified search completion data.

### Initializing a natural language search request

- [`init(naturalLanguageQuery:)`](request/init(naturallanguagequery_)~07e212.md) — Initializes and returns a local search request based on the provided string.
- [`init(naturalLanguageQuery:region:)`](request/init(naturallanguagequery_region_)~b42475.md) — Initializes and returns a local search request based on the provided string and region.

### Configuring the search parameters

- [`addressFilter`](request/addressfilter.md) — A filter that lists which address options to include or exclude in search results.
- [`naturalLanguageQuery`](request/naturallanguagequery.md) — A string containing the desired search item.
- [`region`](request/region.md) — A map region that provides a hint as to where to search.
- [`physicalFeature`](resulttype/physicalfeature.md) — A value that indicates that search results include physical features.
- [`pointOfInterestFilter`](request/pointofinterestfilter.md) — A filter that lists point-of-interest categories to include or exclude in search results.
- [`regionPriority`](request/regionpriority.md) — A value that indicates the importance of the configured region.
- [`resultTypes`](request/resulttypes.md) — The types of items to include in the search results.
- [`MKLocalSearch.Request.ResultType`](request/resulttype.md) — Options that indicate types of search results.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Creating a search request

- [`init(request:)`](init(request_)-12tf0~02cc1e.md) — Creates and returns a search object with the specified parameters.
- [`init(request:)`](init(request_)-9x8kn~5e1248.md) — Creates and returns a search object for fetching points of interest.
- [`MKLocalSearch.ResultType`](resulttype.md) — Options that indicate types of search results.
