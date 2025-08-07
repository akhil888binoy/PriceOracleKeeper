
use crate::configs::envconfig::ENV;
use crate::utils::interfaceutils::AssetInfo;

use once_cell::sync::Lazy;
use std::time::Duration;
use tokio::time::sleep;

use std::collections::HashMap;

pub async fn sleep_ms(ms: u64) {
    sleep(Duration::from_millis(ms)).await;
}

pub static SUPPORTED_PERIODS: Lazy<Vec<&str>> =
    Lazy::new(|| vec!["1m", "5m", "15m", "1h", "4h", "1d"]);

pub static PERIOD_MAP: Lazy<HashMap<&'static str, u64>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert("1m", 60);
    map.insert("5m", 5 * 60);
    map.insert("15m", 15 * 60);
    map.insert("1h", 60 * 60);
    map.insert("4h", 4 * 60 * 60);
    map.insert("1d", 24 * 60 * 60);
    map
});

// pub static SUPPORTED_TOKENS_BITLAYER_TESTNET: Lazy<Vec<&'static str>> = Lazy::new(|| {
//     vec![
//         "WBTC", "WETH", "USDC", "BNB", "SOL", "XRP", "TON", "DOGE", "ADA", "TRX", "SHIB", "AVAX",
//         "DOT", "LINK", "WSTETH", "BTC", "GBP", "AUD", "EUR", "NZD", "DADDY", "ORDI", "IMX", "SAND",
//         "FOKI", "STX", "MERL", "CLT", "DEN", "MIA", "TPA", "MIAB", "NYC", "LAX", "SAN", "SOLB",
//         "SFO", "LAS", "PIT", "PHL", "AUS", "DFW", "IAH", "ATL", "SEA", "PHX", "CHI", "BOS", "PDX",
//         "WDC", "BKN", "USA", "PARIS", "LCY", "CHIR", "DENR", "USDR", "XAU", "XAG", "XPD", "XPT",
//         "NG", "XBR", "ZW", "RC", "US1YTX", "US5YTX", "AU5YTRR", "GB5YTRR", "IN5YTRR",
//     ]
// });


pub static SUPPORTED_TOKENS_MONAD_TESTNET: Lazy<Vec<&'static str>> = Lazy::new(|| {
    vec![
        "MON", "USDC", "WMON", "WBTC" , "AAPL", "GOOGL", "AMZN", "MSFT", "TSLA", "META" , "NVDA" , "XAG" , "XAU" , "WTIIM" , "EUR" ,"AUD", "GBP", "JPY" , "CHF",
    ]
});

pub static SUPPORTED_TOKENS: Lazy<HashMap<String, Vec<&str>>> =
    Lazy::new(|| {
        let mut map = HashMap::new();
        map.insert(   
            "monad_testnet".to_string(),
            SUPPORTED_TOKENS_MONAD_TESTNET.clone(),
        );
        map
    });

pub const PRICE_FETCH_INTERVAL: u64 = 5000;

// pub static TOKEN_INFO: Lazy<HashMap<String, HashMap<String, AssetInfo>>> = Lazy::new(|| {
//     let mut networks = HashMap::new();

//     //Bitlayer Testnet
//     let mut bitlayer_testnet = HashMap::new();

//     //Bitlayer Testnet
//     bitlayer_testnet.insert(
//         "WBTC".to_string(),
//         AssetInfo {
//             token_address: "0x313ea66A1f508B5F2825A626F7a09afeaBE594E1".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "WETH".to_string(),
//         AssetInfo {
//             token_address: "0xbB506faEA96E0329F5Bb5552182DB0b245413A2A".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "USDC".to_string(),
//         AssetInfo {
//             token_address: "0xAc53dF4Adf5edBE466fAF2242277E238E52D466B".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "BNB".to_string(),
//         AssetInfo {
//             token_address: "0x4a43089c6620b75ed2C965AB6d41c62E80E2954B".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "SOL".to_string(),
//         AssetInfo {
//             token_address: "0x3E0911d6C0fa146C3006a2bc186c815fcF566243".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "XRP".to_string(),
//         AssetInfo {
//             token_address: "0xe44e93ce209D44B32263e9487Bb4cDe6507Df44F".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "TON".to_string(),
//         AssetInfo {
//             token_address: "0x5775376a92236BDCB5018655cc12C752c00Fe0b2".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "DOGE".to_string(),
//         AssetInfo {
//             token_address: "0xEdf90028e93aD936cC2329985e61E1a3C5Dcf0E4".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "ADA".to_string(),
//         AssetInfo {
//             token_address: "0x2c77158726951b5558fe0EbE314093375270c60f".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "TRX".to_string(),
//         AssetInfo {
//             token_address: "0xf716602066127E0a34Af03fc19531F0f6318c21A".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "SHIB".to_string(),
//         AssetInfo {
//             token_address: "0xf51201e9BaEBBD71fE94DDAc3d4d9fF287667C60".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "AVAX".to_string(),
//         AssetInfo {
//             token_address: "0xfc73a37Ae52679e7cDb6554B0bE5d0E3100b03D2".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "DOT".to_string(),
//         AssetInfo {
//             token_address: "0x363E6Ba86D5a723C0C7d7fD9B360091293bc0019".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "LINK".to_string(),
//         AssetInfo {
//             token_address: "0x1D43079cb02ffeF63b3e44fdc89dc7B485189711".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "WSTETH".to_string(),
//         AssetInfo {
//             token_address: "0xc060E5567B4F15473b646Cb5b3bbb977eAdA7BFD".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "BTC".to_string(),
//         AssetInfo {
//             token_address: "0x0000000000000000000000000000000000000000".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "GBP".to_string(),
//         AssetInfo {
//             token_address: "0x67E4ce304Bfa9A553d400Af72499c887f7c63858".to_string(),
//             token_decimals: 18,
//         },
//     );
//     bitlayer_testnet.insert(
//         "AUD".to_string(),
//         AssetInfo {
//             token_address: "0xEDFB276A1df4f41FbB4E850e2B5ea92269a83d1E".to_string(),
//             token_decimals: 18,
//         },
//     );
//     bitlayer_testnet.insert(
//         "EUR".to_string(),
//         AssetInfo {
//             token_address: "0x46e3F674d0E9ED964d71355175c511B2FC8B5E6F".to_string(),
//             token_decimals: 18,
//         },
//     );
//     bitlayer_testnet.insert(
//         "NZD".to_string(),
//         AssetInfo {
//             token_address: "0x985CA067d5B4ab4a627658D5fC6c6f181978C24a".to_string(),
//             token_decimals: 18,
//         },
//     );
//     bitlayer_testnet.insert(
//         "DADDY".to_string(),
//         AssetInfo {
//             token_address: "0x4Da72d32492c472C5EC0e2f066F570b227662D37".to_string(),
//             token_decimals: 18,
//         },
//     );
//     bitlayer_testnet.insert(
//         "ORDI".to_string(),
//         AssetInfo {
//             token_address: "0xB7c1b5C1F1dcBa1c87EE0112d61e610F9696bbD7".to_string(),
//             token_decimals: 18,
//         },
//     );
//     bitlayer_testnet.insert(
//         "IMX".to_string(),
//         AssetInfo {
//             token_address: "0x65efc0e6d3c468CeC23550e9C8c8C6F8DEfb7182".to_string(),
//             token_decimals: 18,
//         },
//     );
//     bitlayer_testnet.insert(
//         "SAND".to_string(),
//         AssetInfo {
//             token_address: "0x02111877265f31056b9F3CC07036AD6b9C45F315".to_string(),
//             token_decimals: 18,
//         },
//     );
//     bitlayer_testnet.insert(
//         "FOKI".to_string(),
//         AssetInfo {
//             token_address: "0x3a75478554Ee965bb17f004e4b6ACCc325DE7b5A".to_string(),
//             token_decimals: 18,
//         },
//     );
//     bitlayer_testnet.insert(
//         "STX".to_string(),
//         AssetInfo {
//             token_address: "0xdE60936B0999aB2B0E92311Af12558ae89D675e5".to_string(),
//             token_decimals: 18,
//         },
//     );
//     bitlayer_testnet.insert(
//         "MERL".to_string(),
//         AssetInfo {
//             token_address: "0xA411E9dDF2cc927bf61Af1f738ff4402c2f83c15".to_string(),
//             token_decimals: 18,
//         },
//     );
//     bitlayer_testnet.insert(
//         "CLT".to_string(),
//         AssetInfo {
//             token_address: "0x595D59862c153e7885FD5Fb75eE7aDDf5f8768EB".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "DEN".to_string(),
//         AssetInfo {
//             token_address: "0xB887E13ee67e63b9AFcC11136583E3e792C49003".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "MIA".to_string(),
//         AssetInfo {
//             token_address: "0xc9CB6cC9637c08509002EDBeAB0330CDD4A9D333".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "TPA".to_string(),
//         AssetInfo {
//             token_address: "0x253bd01F34cD1b5CdAEd6F74847eD9D13DD301fE".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "MIAB".to_string(),
//         AssetInfo {
//             token_address: "0xD77aDF1F36BB0422665eD11B1E09BD5CBe052004".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "NYC".to_string(),
//         AssetInfo {
//             token_address: "0xc9Be08D31324B7F19b9f2B4814693372F49D0adD".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "LAX".to_string(),
//         AssetInfo {
//             token_address: "0xb775Bc8970fDD0b140c619b27a3db6E3fefea25A".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "SAN".to_string(),
//         AssetInfo {
//             token_address: "0x98dD36702A96FB835c4b7Dc17D88881c54eDa703".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "SOLB".to_string(),
//         AssetInfo {
//             token_address: "0xC6767F79E9d1AC6624344E2Bb4fbE74e37F73f93".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "SFO".to_string(),
//         AssetInfo {
//             token_address: "0xF99319EDf73D2E3589225336EB93a812d42BD321".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "LAS".to_string(),
//         AssetInfo {
//             token_address: "0xd9312cd0294b15daC2b1baEC59E9A36329dB308a".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "PIT".to_string(),
//         AssetInfo {
//             token_address: "0x0e60C3462a74613a9A130fB65859dd4582D27629".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "PHL".to_string(),
//         AssetInfo {
//             token_address: "0x029E230d0a9BfdfB90d688c951d7A315351E613b".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "AUS".to_string(),
//         AssetInfo {
//             token_address: "0xCACdF34c7acF35bc003be751Aed4D06143Bab4c8".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "DFW".to_string(),
//         AssetInfo {
//             token_address: "0xe0B572D890b7E4c32CF121EFb6f917Fb4c3C0CEe".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "IAH".to_string(),
//         AssetInfo {
//             token_address: "0x9DFd7D76be1BF7d01201d87338dc41C4ea481550".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "ATL".to_string(),
//         AssetInfo {
//             token_address: "0xf82AFB93331DC5Ce40C959Bd7440cbb69785E534".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "SEA".to_string(),
//         AssetInfo {
//             token_address: "0x8f80cdF35C50Be0Aa27C540baEd35CEE25c49F95".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "PHX".to_string(),
//         AssetInfo {
//             token_address: "0x0489E7605186fDAc0ec80Bf99087EAA8e0382a40".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "CHI".to_string(),
//         AssetInfo {
//             token_address: "0x83246B9DC962605Cfb65cb64161c691B37B67065".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "BOS".to_string(),
//         AssetInfo {
//             token_address: "0x67f17cca1337C4bFaa844139f934908ecf984422".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "PDX".to_string(),
//         AssetInfo {
//             token_address: "0xCbD0bcE5FE20f5683C84CbA45E645e6F2ffea5cC".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "WDC".to_string(),
//         AssetInfo {
//             token_address: "0x5D7Ee3e6a2465780B2a6cB0970E0Ca85D1063530".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "BKN".to_string(),
//         AssetInfo {
//             token_address: "0x2bc801c518931fC8B5f540d58694DC5402Ff5eAF".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "USA".to_string(),
//         AssetInfo {
//             token_address: "0x99e95495CBB9ddc59E1538E14F60eCAC1aAc45aD".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "PARIS".to_string(),
//         AssetInfo {
//             token_address: "0x6aa8143ADa3A3A1273da05742Ecf5DCcC911900D".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "LCY".to_string(),
//         AssetInfo {
//             token_address: "0xC45e45E9e525A380047adC22794Bd79E43095D84".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "CHIR".to_string(),
//         AssetInfo {
//             token_address: "0x6c1061Db0FCE9435736718f3371A75da8b7d3E5E".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "DENR".to_string(),
//         AssetInfo {
//             token_address: "0xEC141D6C7C4010846417978D8f7D4674Ec400325".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "USDR".to_string(),
//         AssetInfo {
//             token_address: "0x8054112cB526CF10a8f1c97977D6572a39Fe5eAE".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "XAU".to_string(),
//         AssetInfo {
//             token_address: "0xaF2f1f3173EEC6d9530A3C2cBAA26799571E1a22".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "XAG".to_string(),
//         AssetInfo {
//             token_address: "0x578a1EC389D490953a38AE77D1f2afcBE306d4BF".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "XPD".to_string(),
//         AssetInfo {
//             token_address: "0xE75d46a10D91Af64Dd7978E0768d972F93105cC9".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "XPT".to_string(),
//         AssetInfo {
//             token_address: "0xE89Cf36052d112BC022C01f3aC2b2D3BF641572f".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "NG".to_string(),
//         AssetInfo {
//             token_address: "0x7859b0eE14cDcfEB75B131D80BBF949b6db26640".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "XBR".to_string(),
//         AssetInfo {
//             token_address: "0x9E0BCa368e2a4f45f94c1631762Af051EB08ebcF".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "ZW".to_string(),
//         AssetInfo {
//             token_address: "0x6Db75b0B23abC9bC180E97BB1cDd6c11287CC2fD".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "RC".to_string(),
//         AssetInfo {
//             token_address: "0xF7864154A0f619818cB0602BbaF076c7AAf09AA3".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "US1YTX".to_string(),
//         AssetInfo {
//             token_address: "0x43eCd0A6C256BDfb93E13364b5f56aDDB5E71305".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "US5YTX".to_string(),
//         AssetInfo {
//             token_address: "0x7c4a61b22cd1b4f9a8CAA4ACFad541b793796A2A".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "AU5YTRR".to_string(),
//         AssetInfo {
//             token_address: "0x202Fc380Af3f773a2ff70CDeAc5A23048BE0514c".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "GB5YTRR".to_string(),
//         AssetInfo {
//             token_address: "0x777234DC4Efd2587dD277EA8838DbaE62E4c339b".to_string(),
//             token_decimals: 12,
//         },
//     );
//     bitlayer_testnet.insert(
//         "IN5YTRR".to_string(),
//         AssetInfo {
//             token_address: "0x9563Bf94a640dd9c8c6C6563e3e3a034184AC673".to_string(),
//             token_decimals: 12,
//         },
//     );

//     //INSERTING INTO NETWORK
//     networks.insert("bitlayer_testnet".to_string(), bitlayer_testnet);

//     networks
// });


pub static TOKEN_INFO: Lazy<HashMap<String, HashMap<String, AssetInfo>>> = Lazy::new(|| {
    let mut networks = HashMap::new();

    //Bitlayer Testnet
    let mut monad_testnet = HashMap::new();

    //Bitlayer Testnet
    monad_testnet.insert(
        "MON".to_string(),
        AssetInfo {
            token_address: "0x0000000000000000000000000000000000000000".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "USDC".to_string(),
        AssetInfo {
            token_address: "0xCF45DcDf0d7bB6efF5869C153E821c6059dE32cB".to_string(),
            token_decimals: 24,
        },
    );
    monad_testnet.insert(
        "WMON".to_string(),
        AssetInfo {
            token_address: "0x11dDe3a3A957B48C8CE4aC156361ed16bB645728".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "WBTC".to_string(),
        AssetInfo {
            token_address: "0x3A18878143A521225cbAc504A1d65b9544559b02".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "AAPL".to_string(),
        AssetInfo {
            token_address: "0x6A9B5F561fc646610A14bb9261Db17Ab3dd6B63b".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "GOOGL".to_string(),
        AssetInfo {
            token_address: "0xf0dfB13bF91bA2F4514509Cfa16777D8c772c74a".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "AMZN".to_string(),
        AssetInfo {
            token_address: "0x823d484DbEe5E42635ca0A7eEeFF5adD62d7f591".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "MSFT".to_string(),
        AssetInfo {
            token_address: "0x07C2Dd00a2293b357618ccAaCaf887A76dfa4d49".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "TSLA".to_string(),
        AssetInfo {
            token_address: "0xf728cF3C8156Be050F2d34e9081585Ca39424ad4".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "META".to_string(),
        AssetInfo {
            token_address: "0x41e20c01D3036C46091fBf84115c957182ace3aA".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "NVDA".to_string(),
        AssetInfo {
            token_address: "0x864049c48bb3EDD8F8799F8247e8EF31AB1378B7".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "XAG".to_string(),
        AssetInfo {
            token_address: "0x936d4e9D1EF9b71058b4F1923980BFfdB0aa317D".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "XAU".to_string(),
        AssetInfo {
            token_address: "0x8c7034CDaec1EEAf2a951C13D663bf94b3aEE8Bc".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "WTIIM".to_string(),
        AssetInfo {
            token_address: "0xE69d57482d56F5b99c57cDCC43641a52BCE8901e".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "EUR".to_string(),
        AssetInfo {
            token_address: "0xb21D68B68DCb171030b631240606F3058c86a2dd".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "AUD".to_string(),
        AssetInfo {
            token_address: "0x361d4c5E473b129D2314A52E7f04ca14EA61b55f".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "GBP".to_string(),
        AssetInfo {
            token_address: "0xCc6fB44a9C87649EEaffc041a5F6274B4b3EBa89".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "JPY".to_string(),
        AssetInfo {
            token_address: "0x767D1C6B35527e558d92f040F61065d477446516".to_string(),
            token_decimals: 12,
        },
    );
    monad_testnet.insert(
        "CHF".to_string(),
        AssetInfo {
            token_address: "0x0D8C392134dCC97e257dDd7D837963c92812b27F".to_string(),
            token_decimals: 12,
        },
    );

    
    //INSERTING INTO NETWORK
    networks.insert("monad_testnet".to_string(), monad_testnet);

    networks
});

#[allow(non_snake_case)]
pub fn get_token_addresses() -> HashMap<String, String> {
    let mut TOKEN_ADDRESSES = HashMap::new();
    if let Some(TOKEN_INFO_CHAIN) = TOKEN_INFO.get(&ENV.NETWORK) {
        for (tokensymbol, assetinfo) in TOKEN_INFO_CHAIN.iter() {
            TOKEN_ADDRESSES.insert(tokensymbol.to_string(), assetinfo.token_address.clone());
        }
    }

    return TOKEN_ADDRESSES;
}

#[allow(non_snake_case)]
pub fn get_token_decimals() -> HashMap<String, u64> {
    let mut TOKEN_ADDRESSES = HashMap::new();
    if let Some(TOKEN_INFO_CHAIN) = TOKEN_INFO.get(&ENV.NETWORK) {
        for (tokensymbol, assetinfo) in TOKEN_INFO_CHAIN.iter() {
            TOKEN_ADDRESSES.insert(tokensymbol.to_string(), assetinfo.token_decimals.clone());
        }
    }
    return TOKEN_ADDRESSES;
}

#[derive(Clone)]
pub struct TokenKeyAddress {
    pub key: String,
    pub address: String,
}

pub static TOKENS_MAPPINGS: Lazy<HashMap<String, Vec<TokenKeyAddress>>> = Lazy::new(|| {
    let token_addresses: HashMap<String, String> = get_token_addresses();
    let mut network: HashMap<String, Vec<TokenKeyAddress>> = HashMap::new();
    let mut token_vec: Vec<TokenKeyAddress> = Vec::new();

    for (token_symbol, token_address) in token_addresses.iter() {
        let entry = TokenKeyAddress {
            key: token_symbol.clone(),
            address: token_address.clone(),
        };
        token_vec.push(entry);
    }
    let network_key = match ENV.NETWORK.as_str() {
        "monad_testnet" => "monad_testnet",
        _ => panic!("Network not found"),
    };

    network.insert(network_key.to_string(), token_vec);

    network
});

pub static SYMBOL_TO_ADDRESS_MAPPING: Lazy<HashMap<String, String>> =
    Lazy::new(|| get_token_addresses());

pub static SYMBOL_TO_DECIMAL_MAPPING: Lazy<HashMap<String, u64>> =
    Lazy::new(|| get_token_decimals());

pub static PYTH_ID_TO_TOKEN_MAPPING_MONAD_TESTNET: Lazy<HashMap<&'static str, &'static str>> =
    Lazy::new(|| {
        let mut map = HashMap::new();
        map.insert(
            "eaa020c61cc479712813461ce153894a96a6c00b21ed0cfc2798d1f9a9e9c94a",
            "USDC",
        );
        map.insert(
            "c9d8b075a5c69303365ae23633d4e085199bf5c520a3b90fed1322a0342ffc33",
            "WBTC",
        );
        map.insert(
            "49f6b65cb1de6b10eaf75e7c03ca029c306d0357e91b5311b175084a5ad55688",
            "AAPL",
        );
        map.insert(
            "5a48c03e9b9cb337801073ed9d166817473697efff0d138874e0f6a33d6d5aa6",
            "GOOGL",
        );
        map.insert(
            "b5d0e0fa58a1f8b81498ae670ce93c872d14434b72c364885d4fa1b257cbb07a",
            "AMZN",
        );
        map.insert(
            "d0ca23c1cc005e004ccf1db5bf76aeb6a49218f43dac3d4b275e92de12ded4d1",
            "MSFT",
        );
        map.insert(
            "16dad506d7db8da01c87581c87ca897a012a153557d4d578c3b9c9e1bc0632f1",
            "TSLA",
        );
        map.insert(
            "78a3e3b8e676a8f73c439f5d749737034b139bbbe899ba5775216fba596607fe",
            "META",
        );
        map.insert(
            "b1073854ed24cbc755dc527418f52b7d271f6cc967bbf8d8129112b18860a593",
            "NVDA",
        );
        map.insert(
            "f2fb02c32b055c805e7238d628e5e9dadef274376114eb1f012337cabe93871e",
            "XAG",
        );
        map.insert(
            "765d2ba906dbc32ca17cc11f5310a89e9ee1f6420508c63861f2f8ba4ee34bb2",
            "XAU",
        );
        map.insert(
            "eca3fb7e6be5be55a01678ee00f6405b9e4986e32d539ccd2a06a57e0c615880",
            "WTIIM",
        );
        map.insert(
            "a995d00bb36a63cef7fd2c287dc105fc8f3d93779f062f09551b0af3e81ec30b",
            "EUR",
        );
        map.insert(
            "67a6f93030420c1c9e3fe37c1ab6b77966af82f995944a9fefce357a22854a80",
            "AUD",
        );
        map.insert(
            "84c2dde9633d93d1bcad84e7dc41c9d56578b7ec52fabedc1f335d673df0a7c1",
            "GBP",
        );
        map.insert(
            "ef2c98c804ba503c6a707e38be4dfbb16683775f195b091252bf24693042fd52",
            "JPY",
        );
        map.insert(
            "0b1e3297e69f162877b577b0d6a47a0d63b2392bc8499e6540da4187a63e28f8",
            "CHF",
        );

        map
    });

pub static PYTH_ID_TO_TOKEN_MAPPING: Lazy<
    HashMap<String, &'static Lazy<HashMap<&'static str, &'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert(
        "monad_testnet".to_string(),
        &PYTH_ID_TO_TOKEN_MAPPING_MONAD_TESTNET,
    );
    map
});


pub static PYTH_ID_MONAD_TESTNET: Lazy<Vec<&'static str>> = Lazy::new(|| {
    vec![
        "e62df6c8b4a85fe1a67db44dc12de5db330f7ac66b72dc658afedf0f4a415b43",
        "ff61491a931112ddf1bd8147cd1b641375f79f5825126d665480874634fd0ace",
        "eaa020c61cc479712813461ce153894a96a6c00b21ed0cfc2798d1f9a9e9c94a",
        "c9d8b075a5c69303365ae23633d4e085199bf5c520a3b90fed1322a0342ffc33",
        "49f6b65cb1de6b10eaf75e7c03ca029c306d0357e91b5311b175084a5ad55688",
        "5a48c03e9b9cb337801073ed9d166817473697efff0d138874e0f6a33d6d5aa6",
        "b5d0e0fa58a1f8b81498ae670ce93c872d14434b72c364885d4fa1b257cbb07a",
        "d0ca23c1cc005e004ccf1db5bf76aeb6a49218f43dac3d4b275e92de12ded4d1",
        "16dad506d7db8da01c87581c87ca897a012a153557d4d578c3b9c9e1bc0632f1",
        "78a3e3b8e676a8f73c439f5d749737034b139bbbe899ba5775216fba596607fe",
        "b1073854ed24cbc755dc527418f52b7d271f6cc967bbf8d8129112b18860a593",
        "f2fb02c32b055c805e7238d628e5e9dadef274376114eb1f012337cabe93871e",
        "765d2ba906dbc32ca17cc11f5310a89e9ee1f6420508c63861f2f8ba4ee34bb2",
        "eca3fb7e6be5be55a01678ee00f6405b9e4986e32d539ccd2a06a57e0c615880",
        "a995d00bb36a63cef7fd2c287dc105fc8f3d93779f062f09551b0af3e81ec30b",
        "67a6f93030420c1c9e3fe37c1ab6b77966af82f995944a9fefce357a22854a80",
        "84c2dde9633d93d1bcad84e7dc41c9d56578b7ec52fabedc1f335d673df0a7c1",
        "ef2c98c804ba503c6a707e38be4dfbb16683775f195b091252bf24693042fd52",
        "0b1e3297e69f162877b577b0d6a47a0d63b2392bc8499e6540da4187a63e28f8",
    ]
});

pub static PYTH_ID: Lazy<HashMap<String, &'static Lazy<Vec<&'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert("monad_testnet".to_string(), &PYTH_ID_MONAD_TESTNET);
    map
});


pub static BINANCE_KEYS_MONAD_TESTNET: Lazy<Vec<&'static str>> = Lazy::new(|| {
    vec![
        "WBTCUSDT",
        "USDCUSDT",
    ]
});

pub static BINANCE_KEYS  : Lazy<HashMap<String, &'static Lazy<Vec<&'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert("monad_testnet".to_string() , &BINANCE_KEYS_MONAD_TESTNET );
    map
});     


pub static KUCOIN_KEYS_MONAD_TESTNET: Lazy<Vec<&'static str>> = Lazy::new(|| {
    vec![
        "WBTC-USDT",
        "USDC-USDT",
    ]
});

pub static KUCOIN_KEYS  : Lazy<HashMap<String, &'static Lazy<Vec<&'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert("monad_testnet".to_string() , &KUCOIN_KEYS_MONAD_TESTNET );
    map
});    



pub static MEXC_KEYS_MONAD_TESTNET: Lazy<Vec<&'static str>> = Lazy::new(|| {
    vec![
        "WBTCUSDT",
        "USDCUSDT",
    ]
});

pub static MEXC_KEYS  : Lazy<HashMap<String, &'static Lazy<Vec<&'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert("monad_testnet".to_string() , &MEXC_KEYS_MONAD_TESTNET );
    map
});    


pub static GATE_KEYS_MONAD_TESTNET: Lazy<Vec<&'static str>> = Lazy::new(|| {
    vec![
        "WBTC_USDT",
        "USDC_USDT",
    ]
});

pub static GATE_KEYS  : Lazy<HashMap<String, &'static Lazy<Vec<&'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert("monad_testnet".to_string() , &GATE_KEYS_MONAD_TESTNET );
    map
});    





pub static BYBIT_KEYS_MONAD_TESTNET: Lazy<Vec<&'static str>> = Lazy::new(|| {
    vec![
        "WBTCUSDT",
        "USDCUSDT",
    ]
});

pub static BYBIT_KEYS  : Lazy<HashMap<String, &'static Lazy<Vec<&'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert("monad_testnet".to_string() , &BYBIT_KEYS_MONAD_TESTNET );
    map
});    



pub static OKX_KEYS_MONAD_TESTNET: Lazy<Vec<&'static str>> = Lazy::new(|| {
    vec![
        "WBTC-USDT",
        "USDC-USDT",
    ]
});

pub static OKX_KEYS  : Lazy<HashMap<String, &'static Lazy<Vec<&'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert("monad_testnet".to_string() , &OKX_KEYS_MONAD_TESTNET );
    map
});    


pub static KRAKEN_KEYS_MONAD_TESTNET: Lazy<Vec<&'static str>> = Lazy::new(|| {
    vec![
        "WBTCUSD",
        "USDCUSDT",
    ]
});

pub static KRAKEN_KEYS  : Lazy<HashMap<String, &'static Lazy<Vec<&'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert("monad_testnet".to_string() , &KRAKEN_KEYS_MONAD_TESTNET );
    map
});    






pub static SYMBOL_MAP_BINANCE_MONAD_TESTNET: Lazy<HashMap<&'static str, &'static str>> =
    Lazy::new(|| {
        let mut map = HashMap::new();
        map.insert(
            "WBTCUSDT",
            "WBTC",
        );
        map.insert(
            "USDCUSDT",
            "USDC",
        );
        map
    });


pub static BINANCE_SYMBOL_MAP: Lazy<
    HashMap<String, &'static Lazy<HashMap<&'static str, &'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert(
        "monad_testnet".to_string(),
        &SYMBOL_MAP_BINANCE_MONAD_TESTNET,
    );
    map
}); 


pub static SYMBOL_MAP_KUCOIN_MONAD_TESTNET: Lazy<HashMap<&'static str, &'static str>> =
    Lazy::new(|| {
        let mut map = HashMap::new();
        map.insert(
            "WBTC-USDT",
            "WBTC",
        );
        map.insert(
            "USDC-USDT",
            "USDC",
        );
        map
    });


pub static KUCOIN_SYMBOL_MAP: Lazy<
    HashMap<String, &'static Lazy<HashMap<&'static str, &'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert(
        "monad_testnet".to_string(),
        &SYMBOL_MAP_KUCOIN_MONAD_TESTNET,
    );
    map
}); 


pub static SYMBOL_MAP_MEXC_MONAD_TESTNET: Lazy<HashMap<&'static str, &'static str>> =
    Lazy::new(|| {
        let mut map = HashMap::new();
        map.insert(
            "WBTCUSDT",
            "WBTC",
        );
        map.insert(
            "USDCUSDT",
            "USDC",
        );
        map
    });


pub static MEXC_SYMBOL_MAP: Lazy<
    HashMap<String, &'static Lazy<HashMap<&'static str, &'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert(
        "monad_testnet".to_string(),
        &SYMBOL_MAP_MEXC_MONAD_TESTNET,
    );
    map
}); 




pub static SYMBOL_MAP_GATE_MONAD_TESTNET: Lazy<HashMap<&'static str, &'static str>> =
    Lazy::new(|| {
        let mut map = HashMap::new();
        map.insert(
            "WBTC_USDT",
            "WBTC",
        );
        map.insert(
            "USDC_USDT",
            "USDC",
        );
        map
    });


pub static GATE_SYMBOL_MAP: Lazy<
    HashMap<String, &'static Lazy<HashMap<&'static str, &'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert(
        "monad_testnet".to_string(),
        &SYMBOL_MAP_GATE_MONAD_TESTNET,
    );
    map
}); 




pub static SYMBOL_MAP_BYBIT_MONAD_TESTNET: Lazy<HashMap<&'static str, &'static str>> =
    Lazy::new(|| {
        let mut map = HashMap::new();
        map.insert(
            "WBTCUSDT",
            "WBTC",
        );
        map.insert(
            "USDCUSDT",
            "USDC",
        );
        map
    });


pub static BYBIT_SYMBOL_MAP: Lazy<
    HashMap<String, &'static Lazy<HashMap<&'static str, &'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert(
        "monad_testnet".to_string(),
        &SYMBOL_MAP_BYBIT_MONAD_TESTNET,
    );
    map
}); 


pub static SYMBOL_MAP_OKX_MONAD_TESTNET: Lazy<HashMap<&'static str, &'static str>> =
    Lazy::new(|| {
        let mut map = HashMap::new();
        map.insert(
            "WBTC-USDT",
            "WBTC",
        );
        map.insert(
            "USDC-USDT",
            "USDC",
        );
        map
    });


pub static OKX_SYMBOL_MAP: Lazy<
    HashMap<String, &'static Lazy<HashMap<&'static str, &'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert(
        "monad_testnet".to_string(),
        &SYMBOL_MAP_OKX_MONAD_TESTNET,
    );
    map
});


pub static SYMBOL_MAP_KRAKEN_MONAD_TESTNET: Lazy<HashMap<&'static str, &'static str>> =
    Lazy::new(|| {
        let mut map = HashMap::new();
        map.insert(
            "WBTCUSD",
            "WBTC",
        );
        map.insert(
            "USDCUSDT",
            "USDC",
        );
        map
    });


pub static KRAKEN_SYMBOL_MAP: Lazy<
    HashMap<String, &'static Lazy<HashMap<&'static str, &'static str>>>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert(
        "monad_testnet".to_string(),
        &SYMBOL_MAP_KRAKEN_MONAD_TESTNET,
    );
    map
});


pub static PRICES_MAPPINGS_MONAD_TESTNET: Lazy<HashMap<&'static str, Vec<f64>>> =
    Lazy::new(|| {
        let mut map = HashMap::new();
        map.insert("WBTC", vec![]);
        map.insert("USDC", vec![]);
        map.insert("MON", vec![]);
        map.insert("WMON", vec![]);
        map.insert("AAPL", vec![]);
        map.insert("GOOGL", vec![]);
        map.insert("AMZN", vec![]);
        map.insert("MSFT", vec![]);
        map.insert("TSLA", vec![]);
        map.insert("META", vec![]);
        map.insert("NVDA", vec![]);
        map.insert("XAG", vec![]);
        map.insert("XAU", vec![]);
        map.insert("WTIIM", vec![]);
        map.insert("EUR", vec![]);
        map.insert("AUD", vec![]);
        map.insert("GBP", vec![]);
        map.insert("JPY", vec![]);
        map.insert("CHF", vec![]);
        map
    });


pub static PRICES_MAPPINGS: Lazy<HashMap<String, &'static Lazy<HashMap<&'static str, Vec<f64>>>>> =
    Lazy::new(|| {
        let mut map = HashMap::new();
        map.insert(
            "monad_testnet".to_string(),
            &PRICES_MAPPINGS_MONAD_TESTNET,
        );
        map
    });