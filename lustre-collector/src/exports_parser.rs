// Copyright (c) 2024 DDN. All rights reserved.
// Use of this source code is governed by a MIT-style
// license that can be found in the LICENSE file.

use crate::{
    ExportStats,
    base_parsers::{equals, period},
    stats_parser::stats,
};
use combine::{
    Parser, attempt,
    error::ParseError,
    many, many1,
    parser::char::{alpha_num, string},
    stream::Stream,
    token,
};

/// Parses a single nid
pub(crate) fn nid<I>() -> impl Parser<I, Output = String>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    (
        many1::<String, _, _>(alpha_num().or(period())),
        token('@'),
        many1::<String, _, _>(alpha_num()),
    )
        .map(|(ip, _, lnet)| format!("{ip}@{lnet}"))
        .message("while parsing nid")
}

/// Parses a single obdfilter.*OST*.exports.*.stats line
fn exports_stat<I>() -> impl Parser<I, Output = ExportStats>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    attempt((
        nid().skip(period()),
        string("stats").skip(equals()),
        stats(),
    ))
    .map(|(nid, _, (_, stats))| ExportStats { nid, stats })
    .message("while parsing export_stats")
}

/// Parses multiple obdfilter.*OST*.exports.*.stats lines
pub(crate) fn exports_stats<I>() -> impl Parser<I, Output = Vec<ExportStats>>
where
    I: Stream<Token = char>,
    I::Error: ParseError<I::Token, I::Range, I::Position>,
{
    (many(exports_stat())).map(|x| x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use combine::parser::EasyParser;
    use insta::assert_debug_snapshot;

    #[test]
    fn test_nid_ipv4() {
        let result = nid().easy_parse("10.73.20.21@tcp.stats=");

        assert_eq!(result, Ok(("10.73.20.21@tcp".to_string(), ".stats=")));
    }

    #[test]
    fn test_nid_lo() {
        let result = nid().easy_parse("0@lo.stats=");

        assert_eq!(result, Ok(("0@lo".to_string(), ".stats=")));
    }

    #[test]
    fn test_nid_ipv6() {
        let result = nid().easy_parse("fd00:73:20::12@tcp.stats=");

        assert_eq!(result, Ok(("fd00:73:20::12@tcp".to_string(), ".stats=")));
    }

    #[test]
    fn test_exports_stats_ipv6() {
        let x = r#"0@lo.stats=
snapshot_time             1795771698.979553011 secs.nsecs
start_time                1795707577.876779323 secs.nsecs
elapsed_time              64121.102773688 secs.nsecs
create                    2 samples [usecs] 1997 2377 4374 9638138
statfs                    12521 samples [usecs] 0 129 15410 81048
get_info                  1 samples [usecs] 3046 3046 3046 9278116
fd00:73:20::12@tcp.stats=
snapshot_time             1795771698.979569337 secs.nsecs
start_time                1795707573.839969724 secs.nsecs
elapsed_time              64125.139599613 secs.nsecs
create                    2 samples [usecs] 3 428 431 183193
statfs                    12521 samples [usecs] 0 26 15661 28293
get_info                  1 samples [usecs] 6950 6950 6950 48302500
"#;

        let result = exports_stats().easy_parse(x).unwrap();

        assert_eq!(result.1, "");
        assert_eq!(
            result.0.iter().map(|x| x.nid.as_str()).collect::<Vec<_>>(),
            vec!["0@lo", "fd00:73:20::12@tcp"]
        );
        assert_debug_snapshot!(result);
    }
}
