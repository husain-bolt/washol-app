import Foundation

@main struct Tests {
    static func main() {
        assert(placeLabel(city:"Bandung", district:nil, region:nil, country:"Indonesia") == "Bandung, Indonesia")
        assert(placeLabel(city:" ", district:"Sleman", region:nil, country:"Indonesia") == "Sleman, Indonesia")
        assert(placeLabel(city:"Singapura", district:nil, region:nil, country:"Singapura") == "Singapura")
        assert(placeLabel(city:nil, district:nil, region:nil, country:nil) == nil)
        var local = Calendar(identifier:.gregorian)
        local.timeZone = TimeZone(identifier:"Asia/Jakarta")!
        let jakarta = Schedule(latitude:-6.2, longitude:106.82,calendar:local)
        let start = Date(timeIntervalSince1970:1796086800)
        let days = (0..<40).map { jakarta.day(start.addingTimeInterval(Double($0)*86400)) }
        let all = days.flatMap { $0 }
        assert(all.count == 200)
        assert(zip(all, all.dropFirst()).allSatisfy { $0.date < $1.date })
        assert(all[0].remaining(all[0].date.addingTimeInterval(-3601)) == "01:00:01")
        assert(all.first { $0.date > all[4].date }?.name == "Subuh")
        assert(days[0][1].time == "11:44")
        local.timeZone = TimeZone(identifier:"America/New_York")!
        let ny = Schedule(latitude:40.71,longitude:-74.0,calendar:local).day(start)
        assert(ny.count == 5 && local.component(.day,from:ny[1].date) == 30)
        assert(ny[1].time.hasPrefix("11:"))
        print(ny.map(\.time))
        print(start,days[0].map(\.time))
    }
}
