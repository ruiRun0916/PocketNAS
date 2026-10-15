package main

import (
	"fmt"
	"strings"
)

// =========================================================
// PocketNAS Pro v3.3.7 - Full Spectrum SoC Database
// Complete Multi-Vendor Hardware Specifications & Topology Profiles
// =========================================================

type CPUClusterSpec struct {
	Cores     int    `json:"cores"`
	Model     string `json:"model"`      // e.g. "Cortex-X1", "Cortex-A78", "Oryon", "Cortex-X4"
	ShortName string `json:"short_name"` // e.g. "X1", "A78", "A55"
	MaxMHz    int    `json:"max_mhz"`    // e.g. 2841
}

type SoCSpec struct {
	Vendor     string           `json:"vendor"`      // "Qualcomm", "MediaTek", "Google", "Samsung", "UNISOC", "Rockchip"
	Model      string           `json:"model"`       // e.g. "Snapdragon 888+", "Dimensity 9400"
	ProcessNM  int              `json:"process_nm"`  // e.g. 3, 4, 5, 6, 7
	TotalCores int              `json:"total_cores"` // e.g. 8, 10
	Clusters   []CPUClusterSpec `json:"clusters"`    // Expected cluster breakdown
	GPUModel   string           `json:"gpu_model"`   // e.g. "Adreno 660", "Immortalis-G925"
	Keys       []string         // Matching keys against ro.soc.model, /proc/cpuinfo Hardware, platform
}

func GetShortCoreName(full string) string {
	s := strings.TrimSpace(full)
	if strings.HasPrefix(s, "Cortex-") {
		return strings.TrimPrefix(s, "Cortex-")
	}
	if strings.HasPrefix(s, "Kryo ") {
		parts := strings.Split(s, "(")
		if len(parts) > 1 {
			return strings.TrimSuffix(parts[1], ")")
		}
		return strings.TrimPrefix(s, "Kryo ")
	}
	return s
}

// 全量芯片规格数据库 (支持高通全系、天玑全系、Tensor全系、Exynos全系、紫光展锐、瑞芯微)
var SoCList = []SoCSpec{
	// ==================== Qualcomm 骁龙 8 旗舰 / 次旗舰家族 ====================
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 8 Elite",
		ProcessNM:  3,
		TotalCores: 8,
		GPUModel:   "Adreno 830",
		Keys:       []string{"sm8750", "sun", "sun-p", "sun-q"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Oryon Prime", ShortName: "Oryon-P", MaxMHz: 4320},
			{Cores: 6, Model: "Oryon Performance", ShortName: "Oryon-M", MaxMHz: 3530},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 8 Elite Gen 5",
		ProcessNM:  3,
		TotalCores: 8,
		GPUModel:   "Adreno 840",
		Keys:       []string{"sm8850", "pakala"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Oryon V2 Prime", ShortName: "Oryon-P", MaxMHz: 4500},
			{Cores: 6, Model: "Oryon V2 Performance", ShortName: "Oryon-M", MaxMHz: 3800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 8 Gen 3",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 750",
		Keys:       []string{"sm8650", "pineapple", "pineapple-v2"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X4", ShortName: "X4", MaxMHz: 3300},
			{Cores: 5, Model: "Cortex-A720", ShortName: "A720", MaxMHz: 3150},
			{Cores: 2, Model: "Cortex-A520", ShortName: "A520", MaxMHz: 2270},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 8s Gen 3",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 735",
		Keys:       []string{"sm8635", "cliffs", "volcano"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X4", ShortName: "X4", MaxMHz: 3000},
			{Cores: 4, Model: "Cortex-A720", ShortName: "A720", MaxMHz: 2800},
			{Cores: 3, Model: "Cortex-A520", ShortName: "A520", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 8 Gen 2",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 740",
		Keys:       []string{"sm8550", "kalama"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X3", ShortName: "X3", MaxMHz: 3200},
			{Cores: 2, Model: "Cortex-A715", ShortName: "A715", MaxMHz: 2800},
			{Cores: 2, Model: "Cortex-A710", ShortName: "A710", MaxMHz: 2800},
			{Cores: 3, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 8+ Gen 1",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 730",
		Keys:       []string{"sm8475", "cape"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X2", ShortName: "X2", MaxMHz: 3200},
			{Cores: 3, Model: "Cortex-A710", ShortName: "A710", MaxMHz: 2750},
			{Cores: 4, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 8 Gen 1",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 730",
		Keys:       []string{"sm8450", "taro"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X2", ShortName: "X2", MaxMHz: 3000},
			{Cores: 3, Model: "Cortex-A710", ShortName: "A710", MaxMHz: 2500},
			{Cores: 4, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 888+",
		ProcessNM:  5,
		TotalCores: 8,
		GPUModel:   "Adreno 660",
		Keys:       []string{"sm8350-ac", "sm8350pro", "lahaina-plus", "snapdragon 888+"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X1", ShortName: "X1", MaxMHz: 3000},
			{Cores: 3, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2420},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 888",
		ProcessNM:  5,
		TotalCores: 8,
		GPUModel:   "Adreno 660",
		Keys:       []string{"sm8350", "lahaina", "snapdragon 888"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X1", ShortName: "X1", MaxMHz: 2841},
			{Cores: 3, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2420},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1804},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 870",
		ProcessNM:  7,
		TotalCores: 8,
		GPUModel:   "Adreno 650",
		Keys:       []string{"sm8250-ac", "kona-plus", "snapdragon 870"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A77", ShortName: "A77", MaxMHz: 3200},
			{Cores: 3, Model: "Cortex-A77", ShortName: "A77", MaxMHz: 2420},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1804},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 865+",
		ProcessNM:  7,
		TotalCores: 8,
		GPUModel:   "Adreno 650",
		Keys:       []string{"sm8250-ab"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A77", ShortName: "A77", MaxMHz: 3100},
			{Cores: 3, Model: "Cortex-A77", ShortName: "A77", MaxMHz: 2420},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1804},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 865",
		ProcessNM:  7,
		TotalCores: 8,
		GPUModel:   "Adreno 650",
		Keys:       []string{"sm8250", "kona", "snapdragon 865"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A77", ShortName: "A77", MaxMHz: 2841},
			{Cores: 3, Model: "Cortex-A77", ShortName: "A77", MaxMHz: 2420},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1804},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 855+",
		ProcessNM:  7,
		TotalCores: 8,
		GPUModel:   "Adreno 640",
		Keys:       []string{"sm8150-ac", "sm8150plus", "msmnile-plus"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2960},
			{Cores: 3, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2420},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 855",
		ProcessNM:  7,
		TotalCores: 8,
		GPUModel:   "Adreno 640",
		Keys:       []string{"sm8150", "msmnile"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2841},
			{Cores: 3, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2420},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1780},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 845",
		ProcessNM:  10,
		TotalCores: 8,
		GPUModel:   "Adreno 630",
		Keys:       []string{"sdm845", "napali"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A75", ShortName: "A75", MaxMHz: 2800},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1770},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 835",
		ProcessNM:  10,
		TotalCores: 8,
		GPUModel:   "Adreno 540",
		Keys:       []string{"msm8998"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A73", ShortName: "A73", MaxMHz: 2450},
			{Cores: 4, Model: "Cortex-A53", ShortName: "A53", MaxMHz: 1900},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 821",
		ProcessNM:  14,
		TotalCores: 4,
		GPUModel:   "Adreno 530",
		Keys:       []string{"msm8996pro", "msm8996-pro"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Kryo Gold", ShortName: "Kryo-G", MaxMHz: 2350},
			{Cores: 2, Model: "Kryo Silver", ShortName: "Kryo-S", MaxMHz: 2190},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 820",
		ProcessNM:  14,
		TotalCores: 4,
		GPUModel:   "Adreno 530",
		Keys:       []string{"msm8996"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Kryo Gold", ShortName: "Kryo-G", MaxMHz: 2150},
			{Cores: 2, Model: "Kryo Silver", ShortName: "Kryo-S", MaxMHz: 1590},
		},
	},

	// ==================== Qualcomm 骁龙 7 / 7+ / 7s 系列 ====================
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 7+ Gen 3",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 732",
		Keys:       []string{"sm7675"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X4", ShortName: "X4", MaxMHz: 2800},
			{Cores: 4, Model: "Cortex-A720", ShortName: "A720", MaxMHz: 2600},
			{Cores: 3, Model: "Cortex-A520", ShortName: "A520", MaxMHz: 1900},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 7+ Gen 2",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 725",
		Keys:       []string{"sm7475", "marble"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X2", ShortName: "X2", MaxMHz: 2918},
			{Cores: 3, Model: "Cortex-A710", ShortName: "A710", MaxMHz: 2496},
			{Cores: 4, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 1804},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 7s Gen 3",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 710",
		Keys:       []string{"sm7635"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A720", ShortName: "A720", MaxMHz: 2500},
			{Cores: 3, Model: "Cortex-A720", ShortName: "A720", MaxMHz: 2400},
			{Cores: 4, Model: "Cortex-A520", ShortName: "A520", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 7s Gen 2",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 710",
		Keys:       []string{"sm7435-ab"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2400},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1958},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 7 Gen 3",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 720",
		Keys:       []string{"sm7550", "crow"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A715", ShortName: "A715", MaxMHz: 2630},
			{Cores: 3, Model: "Cortex-A715", ShortName: "A715", MaxMHz: 2400},
			{Cores: 4, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 7 Gen 1",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 644",
		Keys:       []string{"sm7450", "sm7450-ab"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A710", ShortName: "A710", MaxMHz: 2400},
			{Cores: 3, Model: "Cortex-A710", ShortName: "A710", MaxMHz: 2360},
			{Cores: 4, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 782G",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Adreno 642L",
		Keys:       []string{"sm7325-af"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2700},
			{Cores: 3, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2400},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 780G",
		ProcessNM:  5,
		TotalCores: 8,
		GPUModel:   "Adreno 642",
		Keys:       []string{"sm7350", "cedros"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2400},
			{Cores: 3, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2200},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1900},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 778G+",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Adreno 642L",
		Keys:       []string{"sm7325-ae"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2500},
			{Cores: 3, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2400},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 778G",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Adreno 642L",
		Keys:       []string{"sm7325", "yupik"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2400},
			{Cores: 3, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2200},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1900},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 768G",
		ProcessNM:  7,
		TotalCores: 8,
		GPUModel:   "Adreno 620",
		Keys:       []string{"sm7250-ac"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2800},
			{Cores: 1, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2400},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 765G",
		ProcessNM:  7,
		TotalCores: 8,
		GPUModel:   "Adreno 620",
		Keys:       []string{"sm7250", "lito", "snapdragon 765g"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2400},
			{Cores: 1, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2200},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 750G",
		ProcessNM:  8,
		TotalCores: 8,
		GPUModel:   "Adreno 619",
		Keys:       []string{"sm7225"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A77", ShortName: "A77", MaxMHz: 2200},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 732G",
		ProcessNM:  8,
		TotalCores: 8,
		GPUModel:   "Adreno 618",
		Keys:       []string{"sm7150-ac"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2300},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 730G",
		ProcessNM:  8,
		TotalCores: 8,
		GPUModel:   "Adreno 618",
		Keys:       []string{"sm7150"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2200},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 720G",
		ProcessNM:  8,
		TotalCores: 8,
		GPUModel:   "Adreno 618",
		Keys:       []string{"sm7125"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2300},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 710",
		ProcessNM:  10,
		TotalCores: 8,
		GPUModel:   "Adreno 616",
		Keys:       []string{"sdm710", "sdm712"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A75", ShortName: "A75", MaxMHz: 2200},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1700},
		},
	},

	// ==================== Qualcomm 骁龙 6 系列 ====================
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 6s Gen 3",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Adreno 619",
		Keys:       []string{"sm6375-ac"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2300},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 6 Gen 3",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 710",
		Keys:       []string{"sm6475"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2400},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 6 Gen 1",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 710",
		Keys:       []string{"sm6450"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2200},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 695",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Adreno 619",
		Keys:       []string{"sm6375"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2200},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1700},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 690",
		ProcessNM:  8,
		TotalCores: 8,
		GPUModel:   "Adreno 619L",
		Keys:       []string{"sm6350"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A77", ShortName: "A77", MaxMHz: 2000},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1700},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 685",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Adreno 610",
		Keys:       []string{"sm6225-ad"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A73", ShortName: "A73", MaxMHz: 2800},
			{Cores: 4, Model: "Cortex-A53", ShortName: "A53", MaxMHz: 1900},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 680",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Adreno 610",
		Keys:       []string{"sm6225"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A73", ShortName: "A73", MaxMHz: 2400},
			{Cores: 4, Model: "Cortex-A53", ShortName: "A53", MaxMHz: 1900},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 675",
		ProcessNM:  11,
		TotalCores: 8,
		GPUModel:   "Adreno 612",
		Keys:       []string{"sm6150"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2000},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1700},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 670",
		ProcessNM:  10,
		TotalCores: 8,
		GPUModel:   "Adreno 615",
		Keys:       []string{"sdm670"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A75", ShortName: "A75", MaxMHz: 2000},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1700},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 665",
		ProcessNM:  11,
		TotalCores: 8,
		GPUModel:   "Adreno 610",
		Keys:       []string{"sm6125", "trinket"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A73", ShortName: "A73", MaxMHz: 2000},
			{Cores: 4, Model: "Cortex-A53", ShortName: "A53", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 662",
		ProcessNM:  11,
		TotalCores: 8,
		GPUModel:   "Adreno 610",
		Keys:       []string{"sm6115"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A73", ShortName: "A73", MaxMHz: 2000},
			{Cores: 4, Model: "Cortex-A53", ShortName: "A53", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 660",
		ProcessNM:  14,
		TotalCores: 8,
		GPUModel:   "Adreno 512",
		Keys:       []string{"sdm660"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A73", ShortName: "A73", MaxMHz: 2200},
			{Cores: 4, Model: "Cortex-A53", ShortName: "A53", MaxMHz: 1840},
		},
	},

	// ==================== Qualcomm 骁龙 4 系列 ====================
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 4s Gen 2",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 619",
		Keys:       []string{"sm4635"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2000},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 4 Gen 2",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Adreno 613",
		Keys:       []string{"sm4450"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2200},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 4 Gen 1",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Adreno 619",
		Keys:       []string{"sm4375"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2000},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 480+",
		ProcessNM:  8,
		TotalCores: 8,
		GPUModel:   "Adreno 619",
		Keys:       []string{"sm4350-ac"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2200},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 480",
		ProcessNM:  8,
		TotalCores: 8,
		GPUModel:   "Adreno 619",
		Keys:       []string{"sm4350"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2000},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Qualcomm",
		Model:      "Snapdragon 460",
		ProcessNM:  11,
		TotalCores: 8,
		GPUModel:   "Adreno 610",
		Keys:       []string{"sm4250"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A73", ShortName: "A73", MaxMHz: 1800},
			{Cores: 4, Model: "Cortex-A53", ShortName: "A53", MaxMHz: 1800},
		},
	},

	// ==================== MediaTek 天玑 9000 旗舰系列 ====================
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 9400",
		ProcessNM:  3,
		TotalCores: 8,
		GPUModel:   "Immortalis-G925 MC12",
		Keys:       []string{"mt6991", "dimensity 9400", "dimensity9400"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X925", ShortName: "X925", MaxMHz: 3630},
			{Cores: 3, Model: "Cortex-X4", ShortName: "X4", MaxMHz: 3300},
			{Cores: 4, Model: "Cortex-A720", ShortName: "A720", MaxMHz: 2400},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 9300+",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Immortalis-G720 MC12",
		Keys:       []string{"mt6989z", "mt6989-plus", "dimensity 9300+"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X4", ShortName: "X4", MaxMHz: 3400},
			{Cores: 3, Model: "Cortex-X4", ShortName: "X4", MaxMHz: 2850},
			{Cores: 4, Model: "Cortex-A720", ShortName: "A720", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 9300",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Immortalis-G720 MC12",
		Keys:       []string{"mt6989", "dimensity 9300", "dimensity9300"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X4", ShortName: "X4", MaxMHz: 3250},
			{Cores: 3, Model: "Cortex-X4", ShortName: "X4", MaxMHz: 2850},
			{Cores: 4, Model: "Cortex-A720", ShortName: "A720", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 9200+",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Immortalis-G715 MC11",
		Keys:       []string{"mt6985w", "mt6985-plus", "dimensity 9200+"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X3", ShortName: "X3", MaxMHz: 3350},
			{Cores: 3, Model: "Cortex-A715", ShortName: "A715", MaxMHz: 3000},
			{Cores: 4, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 9200",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Immortalis-G715 MC11",
		Keys:       []string{"mt6985", "dimensity 9200"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X3", ShortName: "X3", MaxMHz: 3050},
			{Cores: 3, Model: "Cortex-A715", ShortName: "A715", MaxMHz: 2850},
			{Cores: 4, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 9000+",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Mali-G710 MC10",
		Keys:       []string{"mt6983w", "mt6983-plus", "dimensity 9000+"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X2", ShortName: "X2", MaxMHz: 3200},
			{Cores: 3, Model: "Cortex-A710", ShortName: "A710", MaxMHz: 2850},
			{Cores: 4, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 9000",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Mali-G710 MC10",
		Keys:       []string{"mt6983", "dimensity 9000"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X2", ShortName: "X2", MaxMHz: 3050},
			{Cores: 3, Model: "Cortex-A710", ShortName: "A710", MaxMHz: 2850},
			{Cores: 4, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 1800},
		},
	},

	// ==================== MediaTek 天玑 8000 / 7000 / 6000 系列 ====================
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 8400",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Mali-G720",
		Keys:       []string{"mt6899", "dimensity 8400"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A725", ShortName: "A725", MaxMHz: 3200},
			{Cores: 3, Model: "Cortex-A725", ShortName: "A725", MaxMHz: 3000},
			{Cores: 4, Model: "Cortex-A520", ShortName: "A520", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 8300",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Mali-G615 MC6",
		Keys:       []string{"mt6897", "dimensity 8300"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A715", ShortName: "A715", MaxMHz: 3350},
			{Cores: 4, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 2200},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 8200",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Mali-G610 MC6",
		Keys:       []string{"mt6896", "dimensity 8200"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 3100},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 8100",
		ProcessNM:  5,
		TotalCores: 8,
		GPUModel:   "Mali-G610 MC6",
		Keys:       []string{"mt6895", "dimensity 8100"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2850},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 8000",
		ProcessNM:  5,
		TotalCores: 8,
		GPUModel:   "Mali-G610 MC6",
		Keys:       []string{"mt6895z", "dimensity 8000"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2750},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 7300",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Mali-G615 MC2",
		Keys:       []string{"mt6878", "dimensity 7300"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2500},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 7200",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Mali-G610 MC4",
		Keys:       []string{"mt6886", "dimensity 7200"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A715", ShortName: "A715", MaxMHz: 2800},
			{Cores: 6, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 7050",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Mali-G68 MC4",
		Keys:       []string{"mt6877v", "dimensity 7050"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2600},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 7020",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "IMG BXM-8-256",
		Keys:       []string{"mt6855", "dimensity 7020"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2200},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 6080",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Mali-G57 MC2",
		Keys:       []string{"mt6833p", "dimensity 6080"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2400},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 1200",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Mali-G77 MC9",
		Keys:       []string{"mt6893", "dimensity 1200"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 3000},
			{Cores: 3, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2600},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 1100",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Mali-G77 MC9",
		Keys:       []string{"mt6891", "dimensity 1100"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2600},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Dimensity 1000+",
		ProcessNM:  7,
		TotalCores: 8,
		GPUModel:   "Mali-G77 MC9",
		Keys:       []string{"mt6889z", "mt6889", "dimensity 1000"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A77", ShortName: "A77", MaxMHz: 2600},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "MediaTek",
		Model:      "Helio G99",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Mali-G57 MC2",
		Keys:       []string{"mt6789", "helio g99"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2200},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},

	// ==================== Google Tensor 系列 ====================
	{
		Vendor:     "Google",
		Model:      "Tensor G4",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Mali-G715",
		Keys:       []string{"zuma pro", "tensor g4"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X4", ShortName: "X4", MaxMHz: 3100},
			{Cores: 3, Model: "Cortex-A720", ShortName: "A720", MaxMHz: 2600},
			{Cores: 4, Model: "Cortex-A520", ShortName: "A520", MaxMHz: 1920},
		},
	},
	{
		Vendor:     "Google",
		Model:      "Tensor G3",
		ProcessNM:  4,
		TotalCores: 9,
		GPUModel:   "Mali-G715",
		Keys:       []string{"zuma", "tensor g3"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X3", ShortName: "X3", MaxMHz: 2910},
			{Cores: 4, Model: "Cortex-A715", ShortName: "A715", MaxMHz: 2370},
			{Cores: 4, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 1700},
		},
	},
	{
		Vendor:     "Google",
		Model:      "Tensor G2",
		ProcessNM:  5,
		TotalCores: 8,
		GPUModel:   "Mali-G710 MP7",
		Keys:       []string{"cloudripper", "cheetah", "panther", "tensor g2"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-X1", ShortName: "X1", MaxMHz: 2850},
			{Cores: 2, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2350},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Google",
		Model:      "Tensor G1",
		ProcessNM:  5,
		TotalCores: 8,
		GPUModel:   "Mali-G78 MP20",
		Keys:       []string{"whitechapel", "gs101", "tensor g1", "tensor"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-X1", ShortName: "X1", MaxMHz: 2800},
			{Cores: 2, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2250},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},

	// ==================== Samsung Exynos 系列 ====================
	{
		Vendor:     "Samsung",
		Model:      "Exynos 2400",
		ProcessNM:  4,
		TotalCores: 10,
		GPUModel:   "Xclipse 940",
		Keys:       []string{"s5e9945", "exynos 2400"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X4", ShortName: "X4", MaxMHz: 3200},
			{Cores: 5, Model: "Cortex-A720", ShortName: "A720", MaxMHz: 2900},
			{Cores: 4, Model: "Cortex-A520", ShortName: "A520", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "Samsung",
		Model:      "Exynos 2200",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Xclipse 920",
		Keys:       []string{"s5e9925", "exynos 2200"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X2", ShortName: "X2", MaxMHz: 2800},
			{Cores: 3, Model: "Cortex-A710", ShortName: "A710", MaxMHz: 2520},
			{Cores: 4, Model: "Cortex-A510", ShortName: "A510", MaxMHz: 1820},
		},
	},
	{
		Vendor:     "Samsung",
		Model:      "Exynos 2100",
		ProcessNM:  5,
		TotalCores: 8,
		GPUModel:   "Mali-G78 MP14",
		Keys:       []string{"s5e9840", "exynos 2100"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-X1", ShortName: "X1", MaxMHz: 2900},
			{Cores: 3, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2800},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2200},
		},
	},
	{
		Vendor:     "Samsung",
		Model:      "Exynos 1480",
		ProcessNM:  4,
		TotalCores: 8,
		GPUModel:   "Xclipse 530",
		Keys:       []string{"s5e8845", "exynos 1480"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2750},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "Samsung",
		Model:      "Exynos 1380",
		ProcessNM:  5,
		TotalCores: 8,
		GPUModel:   "Mali-G68 MP5",
		Keys:       []string{"s5e8835", "exynos 1380"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A78", ShortName: "A78", MaxMHz: 2400},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "Samsung",
		Model:      "Exynos 990",
		ProcessNM:  7,
		TotalCores: 8,
		GPUModel:   "Mali-G77 MP11",
		Keys:       []string{"s5e9830", "exynos 990"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Exynos M5", ShortName: "M5", MaxMHz: 2730},
			{Cores: 2, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2500},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},

	// ==================== UNISOC 紫光展锐系列 ====================
	{
		Vendor:     "UNISOC",
		Model:      "UNISOC T820",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Mali-G57 MC4",
		Keys:       []string{"ums9620", "t820"},
		Clusters: []CPUClusterSpec{
			{Cores: 1, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2700},
			{Cores: 3, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2300},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2180},
		},
	},
	{
		Vendor:     "UNISOC",
		Model:      "UNISOC T760",
		ProcessNM:  6,
		TotalCores: 8,
		GPUModel:   "Mali-G57 MC4",
		Keys:       []string{"ums9230", "t760"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2200},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "UNISOC",
		Model:      "UNISOC T618",
		ProcessNM:  12,
		TotalCores: 8,
		GPUModel:   "Mali-G52 MP2",
		Keys:       []string{"ums512", "t618"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A75", ShortName: "A75", MaxMHz: 2000},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
	{
		Vendor:     "UNISOC",
		Model:      "UNISOC T606",
		ProcessNM:  12,
		TotalCores: 8,
		GPUModel:   "Mali-G57 MP1",
		Keys:       []string{"ums9230_2h10", "t606"},
		Clusters: []CPUClusterSpec{
			{Cores: 2, Model: "Cortex-A75", ShortName: "A75", MaxMHz: 1600},
			{Cores: 6, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1600},
		},
	},

	// ==================== Rockchip 瑞芯微系列 ====================
	{
		Vendor:     "Rockchip",
		Model:      "Rockchip RK3588",
		ProcessNM:  8,
		TotalCores: 8,
		GPUModel:   "Mali-G610 MP4",
		Keys:       []string{"rk3588", "rk3588s"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A76", ShortName: "A76", MaxMHz: 2400},
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 1800},
		},
	},
	{
		Vendor:     "Rockchip",
		Model:      "Rockchip RK3568",
		ProcessNM:  22,
		TotalCores: 4,
		GPUModel:   "Mali-G52",
		Keys:       []string{"rk3568", "rk3566"},
		Clusters: []CPUClusterSpec{
			{Cores: 4, Model: "Cortex-A55", ShortName: "A55", MaxMHz: 2000},
		},
	},
}

// ARM MIDR (CPU Implementer + Part Number) 核心解码表
var ARMPartMap = map[string]string{
	// ARM Cortex-A5x 系列 (小核)
	"0x41:0xd03": "Cortex-A53",
	"0x41:0xd04": "Cortex-A35",
	"0x41:0xd05": "Cortex-A55",
	"0x41:0xd46": "Cortex-A510",
	"0x41:0xd80": "Cortex-A520",

	// ARM Cortex-A7x 系列 (大核/中核)
	"0x41:0xd07": "Cortex-A57",
	"0x41:0xd08": "Cortex-A72",
	"0x41:0xd09": "Cortex-A73",
	"0x41:0xd0a": "Cortex-A75",
	"0x41:0xd0b": "Cortex-A76",
	"0x41:0xd0d": "Cortex-A77",
	"0x41:0xd41": "Cortex-A78",
	"0x41:0xd47": "Cortex-A710",
	"0x41:0xd48": "Cortex-A715",
	"0x41:0xd4d": "Cortex-A720",
	"0x41:0xd81": "Cortex-A725",
	"0x41:0xd83": "Cortex-A730",

	// ARM Cortex-X 系列 (超大核)
	"0x41:0xd44": "Cortex-X1",
	"0x41:0xd4c": "Cortex-X2",
	"0x41:0xd4e": "Cortex-X3",
	"0x41:0xd4f": "Cortex-X4",
	"0x41:0xd85": "Cortex-X925",

	// Qualcomm Kryo / Oryon 自研/半自研架构
	"0x51:0x800": "Kryo 280",
	"0x51:0x801": "Kryo 385",
	"0x51:0x802": "Kryo 385 Gold",
	"0x51:0x803": "Kryo 385 Silver",
	"0x51:0x804": "Kryo 485 Gold",
	"0x51:0x805": "Kryo 485 Silver",
	"0x51:0x001": "Oryon",
	"0x51:0x002": "Oryon Prime",
	"0x51:0x003": "Oryon Performance",
}

// 根据 MIDR Implementer 和 Part 获取核心架构名
func DecodeARMCpuPart(implementer string, part string) string {
	imp := strings.ToLower(strings.TrimSpace(implementer))
	p := strings.ToLower(strings.TrimSpace(part))
	if !strings.HasPrefix(imp, "0x") && imp != "" {
		imp = "0x" + imp
	}
	if !strings.HasPrefix(p, "0x") && p != "" {
		p = "0x" + p
	}

	key := fmt.Sprintf("%s:%s", imp, p)
	if model, ok := ARMPartMap[key]; ok {
		return model
	}
	return ""
}

// 依据系统特征检索匹配 SoC 数据库
func MatchSoCDatabase(rawKeywords []string) (*SoCSpec, bool) {
	for _, raw := range rawKeywords {
		k := strings.ToLower(strings.TrimSpace(raw))
		if k == "" || k == "unknown" || k == "default" {
			continue
		}

		for _, soc := range SoCList {
			if strings.EqualFold(soc.Model, k) || strings.Contains(strings.ToLower(soc.Model), k) {
				return &soc, true
			}
			for _, key := range soc.Keys {
				if strings.Contains(k, key) || strings.Contains(key, k) {
					return &soc, true
				}
			}
		}
	}
	return nil, false
}
