//! Full-spectrum static SoC database and ARM MIDR core decoder.
//!
//! Zero heap allocation at startup: all entries live in `.rodata`.

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct CpuClusterSpec {
    pub cores: u32,
    pub model: &'static str,
    pub short_name: &'static str,
    pub max_mhz: u32,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct SocSpec {
    pub vendor: &'static str,
    pub model: &'static str,
    pub process_nm: u32,
    pub total_cores: u32,
    pub gpu_model: &'static str,
    pub keys: &'static [&'static str],
    pub clusters: &'static [CpuClusterSpec],
}

pub fn get_short_core_name(full: &str) -> String {
    let s = full.trim();
    if let Some(rest) = s.strip_prefix("Cortex-") {
        return rest.to_string();
    }
    if let Some(rest) = s.strip_prefix("Kryo ") {
        if let Some((_, inside)) = rest.split_once('(') {
            return inside.trim_end_matches(')').to_string();
        }
        return rest.to_string();
    }
    s.to_string()
}

pub static SOC_LIST: &[SocSpec] = &[
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 8 Elite",
        process_nm: 3,
        total_cores: 8,
        gpu_model: "Adreno 830",
        keys: &["sm8750", "sun", "sun-p", "sun-q"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Oryon Prime", short_name: "Oryon-P", max_mhz: 4320 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 8 Elite Gen 5",
        process_nm: 3,
        total_cores: 8,
        gpu_model: "Adreno 840",
        keys: &["sm8850", "pakala"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Oryon V2 Prime", short_name: "Oryon-P", max_mhz: 4500 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 8 Gen 3",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 750",
        keys: &["sm8650", "pineapple", "pineapple-v2"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X4", short_name: "X4", max_mhz: 3300 },
            CpuClusterSpec { cores: 5, model: "Cortex-A720", short_name: "A720", max_mhz: 3150 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 8s Gen 3",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 735",
        keys: &["sm8635", "cliffs", "volcano"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X4", short_name: "X4", max_mhz: 3000 },
            CpuClusterSpec { cores: 4, model: "Cortex-A720", short_name: "A720", max_mhz: 2800 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 8 Gen 2",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 740",
        keys: &["sm8550", "kalama"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X3", short_name: "X3", max_mhz: 3200 },
            CpuClusterSpec { cores: 2, model: "Cortex-A715", short_name: "A715", max_mhz: 2800 },
            CpuClusterSpec { cores: 2, model: "Cortex-A710", short_name: "A710", max_mhz: 2800 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 8+ Gen 1",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 730",
        keys: &["sm8475", "cape"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X2", short_name: "X2", max_mhz: 3200 },
            CpuClusterSpec { cores: 3, model: "Cortex-A710", short_name: "A710", max_mhz: 2750 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 8 Gen 1",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 730",
        keys: &["sm8450", "taro"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X2", short_name: "X2", max_mhz: 3000 },
            CpuClusterSpec { cores: 3, model: "Cortex-A710", short_name: "A710", max_mhz: 2500 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 888+",
        process_nm: 5,
        total_cores: 8,
        gpu_model: "Adreno 660",
        keys: &["sm8350-ac", "sm8350pro", "lahaina-plus", "snapdragon 888+"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X1", short_name: "X1", max_mhz: 3000 },
            CpuClusterSpec { cores: 3, model: "Cortex-A78", short_name: "A78", max_mhz: 2420 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 888",
        process_nm: 5,
        total_cores: 8,
        gpu_model: "Adreno 660",
        keys: &["sm8350", "lahaina", "snapdragon 888"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X1", short_name: "X1", max_mhz: 2841 },
            CpuClusterSpec { cores: 3, model: "Cortex-A78", short_name: "A78", max_mhz: 2420 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 870",
        process_nm: 7,
        total_cores: 8,
        gpu_model: "Adreno 650",
        keys: &["sm8250-ac", "kona-plus", "snapdragon 870"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A77", short_name: "A77", max_mhz: 3200 },
            CpuClusterSpec { cores: 3, model: "Cortex-A77", short_name: "A77", max_mhz: 2420 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 865+",
        process_nm: 7,
        total_cores: 8,
        gpu_model: "Adreno 650",
        keys: &["sm8250-ab"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A77", short_name: "A77", max_mhz: 3100 },
            CpuClusterSpec { cores: 3, model: "Cortex-A77", short_name: "A77", max_mhz: 2420 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 865",
        process_nm: 7,
        total_cores: 8,
        gpu_model: "Adreno 650",
        keys: &["sm8250", "kona", "snapdragon 865"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A77", short_name: "A77", max_mhz: 2841 },
            CpuClusterSpec { cores: 3, model: "Cortex-A77", short_name: "A77", max_mhz: 2420 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 855+",
        process_nm: 7,
        total_cores: 8,
        gpu_model: "Adreno 640",
        keys: &["sm8150-ac", "sm8150plus", "msmnile-plus"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A76", short_name: "A76", max_mhz: 2960 },
            CpuClusterSpec { cores: 3, model: "Cortex-A76", short_name: "A76", max_mhz: 2420 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 855",
        process_nm: 7,
        total_cores: 8,
        gpu_model: "Adreno 640",
        keys: &["sm8150", "msmnile"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A76", short_name: "A76", max_mhz: 2841 },
            CpuClusterSpec { cores: 3, model: "Cortex-A76", short_name: "A76", max_mhz: 2420 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 845",
        process_nm: 10,
        total_cores: 8,
        gpu_model: "Adreno 630",
        keys: &["sdm845", "napali"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A75", short_name: "A75", max_mhz: 2800 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 835",
        process_nm: 10,
        total_cores: 8,
        gpu_model: "Adreno 540",
        keys: &["msm8998"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A73", short_name: "A73", max_mhz: 2450 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 821",
        process_nm: 14,
        total_cores: 4,
        gpu_model: "Adreno 530",
        keys: &["msm8996pro", "msm8996-pro"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Kryo Gold", short_name: "Kryo-G", max_mhz: 2350 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 820",
        process_nm: 14,
        total_cores: 4,
        gpu_model: "Adreno 530",
        keys: &["msm8996"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Kryo Gold", short_name: "Kryo-G", max_mhz: 2150 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 7+ Gen 3",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 732",
        keys: &["sm7675"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X4", short_name: "X4", max_mhz: 2800 },
            CpuClusterSpec { cores: 4, model: "Cortex-A720", short_name: "A720", max_mhz: 2600 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 7+ Gen 2",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 725",
        keys: &["sm7475", "marble"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X2", short_name: "X2", max_mhz: 2918 },
            CpuClusterSpec { cores: 3, model: "Cortex-A710", short_name: "A710", max_mhz: 2496 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 7s Gen 3",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 710",
        keys: &["sm7635"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A720", short_name: "A720", max_mhz: 2500 },
            CpuClusterSpec { cores: 3, model: "Cortex-A720", short_name: "A720", max_mhz: 2400 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 7s Gen 2",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 710",
        keys: &["sm7435-ab"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A78", short_name: "A78", max_mhz: 2400 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 7 Gen 3",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 720",
        keys: &["sm7550", "crow"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A715", short_name: "A715", max_mhz: 2630 },
            CpuClusterSpec { cores: 3, model: "Cortex-A715", short_name: "A715", max_mhz: 2400 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 7 Gen 1",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 644",
        keys: &["sm7450", "sm7450-ab"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A710", short_name: "A710", max_mhz: 2400 },
            CpuClusterSpec { cores: 3, model: "Cortex-A710", short_name: "A710", max_mhz: 2360 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 782G",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Adreno 642L",
        keys: &["sm7325-af"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A78", short_name: "A78", max_mhz: 2700 },
            CpuClusterSpec { cores: 3, model: "Cortex-A78", short_name: "A78", max_mhz: 2400 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 780G",
        process_nm: 5,
        total_cores: 8,
        gpu_model: "Adreno 642",
        keys: &["sm7350", "cedros"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A78", short_name: "A78", max_mhz: 2400 },
            CpuClusterSpec { cores: 3, model: "Cortex-A78", short_name: "A78", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 778G+",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Adreno 642L",
        keys: &["sm7325-ae"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A78", short_name: "A78", max_mhz: 2500 },
            CpuClusterSpec { cores: 3, model: "Cortex-A78", short_name: "A78", max_mhz: 2400 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 778G",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Adreno 642L",
        keys: &["sm7325", "yupik"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A78", short_name: "A78", max_mhz: 2400 },
            CpuClusterSpec { cores: 3, model: "Cortex-A78", short_name: "A78", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 768G",
        process_nm: 7,
        total_cores: 8,
        gpu_model: "Adreno 620",
        keys: &["sm7250-ac"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A76", short_name: "A76", max_mhz: 2800 },
            CpuClusterSpec { cores: 1, model: "Cortex-A76", short_name: "A76", max_mhz: 2400 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 765G",
        process_nm: 7,
        total_cores: 8,
        gpu_model: "Adreno 620",
        keys: &["sm7250", "lito", "snapdragon 765g"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A76", short_name: "A76", max_mhz: 2400 },
            CpuClusterSpec { cores: 1, model: "Cortex-A76", short_name: "A76", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 750G",
        process_nm: 8,
        total_cores: 8,
        gpu_model: "Adreno 619",
        keys: &["sm7225"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A77", short_name: "A77", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 732G",
        process_nm: 8,
        total_cores: 8,
        gpu_model: "Adreno 618",
        keys: &["sm7150-ac"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A76", short_name: "A76", max_mhz: 2300 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 730G",
        process_nm: 8,
        total_cores: 8,
        gpu_model: "Adreno 618",
        keys: &["sm7150"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A76", short_name: "A76", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 720G",
        process_nm: 8,
        total_cores: 8,
        gpu_model: "Adreno 618",
        keys: &["sm7125"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A76", short_name: "A76", max_mhz: 2300 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 710",
        process_nm: 10,
        total_cores: 8,
        gpu_model: "Adreno 616",
        keys: &["sdm710", "sdm712"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A75", short_name: "A75", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 6s Gen 3",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Adreno 619",
        keys: &["sm6375-ac"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A78", short_name: "A78", max_mhz: 2300 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 6 Gen 3",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 710",
        keys: &["sm6475"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A78", short_name: "A78", max_mhz: 2400 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 6 Gen 1",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 710",
        keys: &["sm6450"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A78", short_name: "A78", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 695",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Adreno 619",
        keys: &["sm6375"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A78", short_name: "A78", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 690",
        process_nm: 8,
        total_cores: 8,
        gpu_model: "Adreno 619L",
        keys: &["sm6350"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A77", short_name: "A77", max_mhz: 2000 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 685",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Adreno 610",
        keys: &["sm6225-ad"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A73", short_name: "A73", max_mhz: 2800 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 680",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Adreno 610",
        keys: &["sm6225"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A73", short_name: "A73", max_mhz: 2400 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 675",
        process_nm: 11,
        total_cores: 8,
        gpu_model: "Adreno 612",
        keys: &["sm6150"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A76", short_name: "A76", max_mhz: 2000 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 670",
        process_nm: 10,
        total_cores: 8,
        gpu_model: "Adreno 615",
        keys: &["sdm670"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A75", short_name: "A75", max_mhz: 2000 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 665",
        process_nm: 11,
        total_cores: 8,
        gpu_model: "Adreno 610",
        keys: &["sm6125", "trinket"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A73", short_name: "A73", max_mhz: 2000 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 662",
        process_nm: 11,
        total_cores: 8,
        gpu_model: "Adreno 610",
        keys: &["sm6115"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A73", short_name: "A73", max_mhz: 2000 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 660",
        process_nm: 14,
        total_cores: 8,
        gpu_model: "Adreno 512",
        keys: &["sdm660"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A73", short_name: "A73", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 4s Gen 2",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 619",
        keys: &["sm4635"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A78", short_name: "A78", max_mhz: 2000 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 4 Gen 2",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Adreno 613",
        keys: &["sm4450"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A78", short_name: "A78", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 4 Gen 1",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Adreno 619",
        keys: &["sm4375"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A78", short_name: "A78", max_mhz: 2000 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 480+",
        process_nm: 8,
        total_cores: 8,
        gpu_model: "Adreno 619",
        keys: &["sm4350-ac"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A76", short_name: "A76", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 480",
        process_nm: 8,
        total_cores: 8,
        gpu_model: "Adreno 619",
        keys: &["sm4350"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A76", short_name: "A76", max_mhz: 2000 },
        ],
    },
    SocSpec {
        vendor: "Qualcomm",
        model: "Snapdragon 460",
        process_nm: 11,
        total_cores: 8,
        gpu_model: "Adreno 610",
        keys: &["sm4250"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A73", short_name: "A73", max_mhz: 1800 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 9400",
        process_nm: 3,
        total_cores: 8,
        gpu_model: "Immortalis-G925 MC12",
        keys: &["mt6991", "dimensity 9400", "dimensity9400"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X925", short_name: "X925", max_mhz: 3630 },
            CpuClusterSpec { cores: 3, model: "Cortex-X4", short_name: "X4", max_mhz: 3300 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 9300+",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Immortalis-G720 MC12",
        keys: &["mt6989z", "mt6989-plus", "dimensity 9300+"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X4", short_name: "X4", max_mhz: 3400 },
            CpuClusterSpec { cores: 3, model: "Cortex-X4", short_name: "X4", max_mhz: 2850 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 9300",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Immortalis-G720 MC12",
        keys: &["mt6989", "dimensity 9300", "dimensity9300"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X4", short_name: "X4", max_mhz: 3250 },
            CpuClusterSpec { cores: 3, model: "Cortex-X4", short_name: "X4", max_mhz: 2850 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 9200+",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Immortalis-G715 MC11",
        keys: &["mt6985w", "mt6985-plus", "dimensity 9200+"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X3", short_name: "X3", max_mhz: 3350 },
            CpuClusterSpec { cores: 3, model: "Cortex-A715", short_name: "A715", max_mhz: 3000 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 9200",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Immortalis-G715 MC11",
        keys: &["mt6985", "dimensity 9200"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X3", short_name: "X3", max_mhz: 3050 },
            CpuClusterSpec { cores: 3, model: "Cortex-A715", short_name: "A715", max_mhz: 2850 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 9000+",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Mali-G710 MC10",
        keys: &["mt6983w", "mt6983-plus", "dimensity 9000+"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X2", short_name: "X2", max_mhz: 3200 },
            CpuClusterSpec { cores: 3, model: "Cortex-A710", short_name: "A710", max_mhz: 2850 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 9000",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Mali-G710 MC10",
        keys: &["mt6983", "dimensity 9000"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X2", short_name: "X2", max_mhz: 3050 },
            CpuClusterSpec { cores: 3, model: "Cortex-A710", short_name: "A710", max_mhz: 2850 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 8400",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Mali-G720",
        keys: &["mt6899", "dimensity 8400"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A725", short_name: "A725", max_mhz: 3200 },
            CpuClusterSpec { cores: 3, model: "Cortex-A725", short_name: "A725", max_mhz: 3000 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 8300",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Mali-G615 MC6",
        keys: &["mt6897", "dimensity 8300"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A715", short_name: "A715", max_mhz: 3350 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 8200",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Mali-G610 MC6",
        keys: &["mt6896", "dimensity 8200"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A78", short_name: "A78", max_mhz: 3100 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 8100",
        process_nm: 5,
        total_cores: 8,
        gpu_model: "Mali-G610 MC6",
        keys: &["mt6895", "dimensity 8100"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A78", short_name: "A78", max_mhz: 2850 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 8000",
        process_nm: 5,
        total_cores: 8,
        gpu_model: "Mali-G610 MC6",
        keys: &["mt6895z", "dimensity 8000"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A78", short_name: "A78", max_mhz: 2750 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 7300",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Mali-G615 MC2",
        keys: &["mt6878", "dimensity 7300"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A78", short_name: "A78", max_mhz: 2500 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 7200",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Mali-G610 MC4",
        keys: &["mt6886", "dimensity 7200"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A715", short_name: "A715", max_mhz: 2800 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 7050",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Mali-G68 MC4",
        keys: &["mt6877v", "dimensity 7050"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A78", short_name: "A78", max_mhz: 2600 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 7020",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "IMG BXM-8-256",
        keys: &["mt6855", "dimensity 7020"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A78", short_name: "A78", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 6080",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Mali-G57 MC2",
        keys: &["mt6833p", "dimensity 6080"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A76", short_name: "A76", max_mhz: 2400 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 1200",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Mali-G77 MC9",
        keys: &["mt6893", "dimensity 1200"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A78", short_name: "A78", max_mhz: 3000 },
            CpuClusterSpec { cores: 3, model: "Cortex-A78", short_name: "A78", max_mhz: 2600 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 1100",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Mali-G77 MC9",
        keys: &["mt6891", "dimensity 1100"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A78", short_name: "A78", max_mhz: 2600 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Dimensity 1000+",
        process_nm: 7,
        total_cores: 8,
        gpu_model: "Mali-G77 MC9",
        keys: &["mt6889z", "mt6889", "dimensity 1000"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A77", short_name: "A77", max_mhz: 2600 },
        ],
    },
    SocSpec {
        vendor: "MediaTek",
        model: "Helio G99",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Mali-G57 MC2",
        keys: &["mt6789", "helio g99"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A76", short_name: "A76", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "Google",
        model: "Tensor G4",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Mali-G715",
        keys: &["zuma pro", "tensor g4"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X4", short_name: "X4", max_mhz: 3100 },
            CpuClusterSpec { cores: 3, model: "Cortex-A720", short_name: "A720", max_mhz: 2600 },
        ],
    },
    SocSpec {
        vendor: "Google",
        model: "Tensor G3",
        process_nm: 4,
        total_cores: 9,
        gpu_model: "Mali-G715",
        keys: &["zuma", "tensor g3"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X3", short_name: "X3", max_mhz: 2910 },
            CpuClusterSpec { cores: 4, model: "Cortex-A715", short_name: "A715", max_mhz: 2370 },
        ],
    },
    SocSpec {
        vendor: "Google",
        model: "Tensor G2",
        process_nm: 5,
        total_cores: 8,
        gpu_model: "Mali-G710 MP7",
        keys: &["cloudripper", "cheetah", "panther", "tensor g2"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-X1", short_name: "X1", max_mhz: 2850 },
            CpuClusterSpec { cores: 2, model: "Cortex-A78", short_name: "A78", max_mhz: 2350 },
        ],
    },
    SocSpec {
        vendor: "Google",
        model: "Tensor G1",
        process_nm: 5,
        total_cores: 8,
        gpu_model: "Mali-G78 MP20",
        keys: &["whitechapel", "gs101", "tensor g1", "tensor"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-X1", short_name: "X1", max_mhz: 2800 },
            CpuClusterSpec { cores: 2, model: "Cortex-A76", short_name: "A76", max_mhz: 2250 },
        ],
    },
    SocSpec {
        vendor: "Samsung",
        model: "Exynos 2400",
        process_nm: 4,
        total_cores: 10,
        gpu_model: "Xclipse 940",
        keys: &["s5e9945", "exynos 2400"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X4", short_name: "X4", max_mhz: 3200 },
            CpuClusterSpec { cores: 5, model: "Cortex-A720", short_name: "A720", max_mhz: 2900 },
        ],
    },
    SocSpec {
        vendor: "Samsung",
        model: "Exynos 2200",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Xclipse 920",
        keys: &["s5e9925", "exynos 2200"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X2", short_name: "X2", max_mhz: 2800 },
            CpuClusterSpec { cores: 3, model: "Cortex-A710", short_name: "A710", max_mhz: 2520 },
        ],
    },
    SocSpec {
        vendor: "Samsung",
        model: "Exynos 2100",
        process_nm: 5,
        total_cores: 8,
        gpu_model: "Mali-G78 MP14",
        keys: &["s5e9840", "exynos 2100"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-X1", short_name: "X1", max_mhz: 2900 },
            CpuClusterSpec { cores: 3, model: "Cortex-A78", short_name: "A78", max_mhz: 2800 },
        ],
    },
    SocSpec {
        vendor: "Samsung",
        model: "Exynos 1480",
        process_nm: 4,
        total_cores: 8,
        gpu_model: "Xclipse 530",
        keys: &["s5e8845", "exynos 1480"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A78", short_name: "A78", max_mhz: 2750 },
        ],
    },
    SocSpec {
        vendor: "Samsung",
        model: "Exynos 1380",
        process_nm: 5,
        total_cores: 8,
        gpu_model: "Mali-G68 MP5",
        keys: &["s5e8835", "exynos 1380"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A78", short_name: "A78", max_mhz: 2400 },
        ],
    },
    SocSpec {
        vendor: "Samsung",
        model: "Exynos 990",
        process_nm: 7,
        total_cores: 8,
        gpu_model: "Mali-G77 MP11",
        keys: &["s5e9830", "exynos 990"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Exynos M5", short_name: "M5", max_mhz: 2730 },
            CpuClusterSpec { cores: 2, model: "Cortex-A76", short_name: "A76", max_mhz: 2500 },
        ],
    },
    SocSpec {
        vendor: "UNISOC",
        model: "UNISOC T820",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Mali-G57 MC4",
        keys: &["ums9620", "t820"],
        clusters: &[
            CpuClusterSpec { cores: 1, model: "Cortex-A76", short_name: "A76", max_mhz: 2700 },
            CpuClusterSpec { cores: 3, model: "Cortex-A76", short_name: "A76", max_mhz: 2300 },
        ],
    },
    SocSpec {
        vendor: "UNISOC",
        model: "UNISOC T760",
        process_nm: 6,
        total_cores: 8,
        gpu_model: "Mali-G57 MC4",
        keys: &["ums9230", "t760"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A76", short_name: "A76", max_mhz: 2200 },
        ],
    },
    SocSpec {
        vendor: "UNISOC",
        model: "UNISOC T618",
        process_nm: 12,
        total_cores: 8,
        gpu_model: "Mali-G52 MP2",
        keys: &["ums512", "t618"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A75", short_name: "A75", max_mhz: 2000 },
        ],
    },
    SocSpec {
        vendor: "UNISOC",
        model: "UNISOC T606",
        process_nm: 12,
        total_cores: 8,
        gpu_model: "Mali-G57 MP1",
        keys: &["ums9230_2h10", "t606"],
        clusters: &[
            CpuClusterSpec { cores: 2, model: "Cortex-A75", short_name: "A75", max_mhz: 1600 },
        ],
    },
    SocSpec {
        vendor: "Rockchip",
        model: "Rockchip RK3588",
        process_nm: 8,
        total_cores: 8,
        gpu_model: "Mali-G610 MP4",
        keys: &["rk3588", "rk3588s"],
        clusters: &[
            CpuClusterSpec { cores: 4, model: "Cortex-A76", short_name: "A76", max_mhz: 2400 },
        ],
    },
    SocSpec {
        vendor: "Rockchip",
        model: "Rockchip RK3568",
        process_nm: 22,
        total_cores: 4,
        gpu_model: "Mali-G52",
        keys: &["rk3568", "rk3566"],
        clusters: &[
        ],
    },
];

pub fn decode_arm_cpu_part(implementer: &str, part: &str) -> &'static str {
    let mut imp = implementer.trim().to_ascii_lowercase();
    let mut p = part.trim().to_ascii_lowercase();
    if !imp.is_empty() && !imp.starts_with("0x") {
        imp.insert_str(0, "0x");
    }
    if !p.is_empty() && !p.starts_with("0x") {
        p.insert_str(0, "0x");
    }
    match (imp.as_str(), p.as_str()) {
        ("0x41", "0xd03") => "Cortex-A53",
        ("0x41", "0xd04") => "Cortex-A35",
        ("0x41", "0xd05") => "Cortex-A55",
        ("0x41", "0xd46") => "Cortex-A510",
        ("0x41", "0xd80") => "Cortex-A520",
        ("0x41", "0xd07") => "Cortex-A57",
        ("0x41", "0xd08") => "Cortex-A72",
        ("0x41", "0xd09") => "Cortex-A73",
        ("0x41", "0xd0a") => "Cortex-A75",
        ("0x41", "0xd0b") => "Cortex-A76",
        ("0x41", "0xd0d") => "Cortex-A77",
        ("0x41", "0xd41") => "Cortex-A78",
        ("0x41", "0xd47") => "Cortex-A710",
        ("0x41", "0xd48") => "Cortex-A715",
        ("0x41", "0xd4d") => "Cortex-A720",
        ("0x41", "0xd81") => "Cortex-A725",
        ("0x41", "0xd83") => "Cortex-A730",
        ("0x41", "0xd44") => "Cortex-X1",
        ("0x41", "0xd4c") => "Cortex-X2",
        ("0x41", "0xd4e") => "Cortex-X3",
        ("0x41", "0xd4f") => "Cortex-X4",
        ("0x41", "0xd85") => "Cortex-X925",
        ("0x51", "0x800") => "Kryo 280",
        ("0x51", "0x801") => "Kryo 385",
        ("0x51", "0x802") => "Kryo 385 Gold",
        ("0x51", "0x803") => "Kryo 385 Silver",
        ("0x51", "0x804") => "Kryo 485 Gold",
        ("0x51", "0x805") => "Kryo 485 Silver",
        ("0x51", "0x001") => "Oryon",
        ("0x51", "0x002") => "Oryon Prime",
        ("0x51", "0x003") => "Oryon Performance",
        _ => "",
    }
}

pub fn match_soc_database(raw_keywords: &[String]) -> Option<&'static SocSpec> {
    for raw in raw_keywords {
        let k = raw.trim().to_ascii_lowercase();
        if k.is_empty() || k == "unknown" || k == "default" {
            continue;
        }
        for soc in SOC_LIST {
            let model_lower = soc.model.to_ascii_lowercase();
            if model_lower == k || model_lower.contains(&k) {
                return Some(soc);
            }
            for key in soc.keys {
                if k.contains(key) || key.contains(k.as_str()) {
                    return Some(soc);
                }
            }
        }
    }
    None
}
