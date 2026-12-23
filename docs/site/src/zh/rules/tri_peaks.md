[English (US)](../../rules/tri_peaks.md) · [Polski](../../pl/rules/tri_peaks.md) · [Deutsch](../../de/rules/tri_peaks.md) · [Français](../../fr/rules/tri_peaks.md) · [Italiano](../../it/rules/tri_peaks.md) · [Português (Brasil)](../../pt-br/rules/tri_peaks.md) · [Українська](../../uk/rules/tri_peaks.md) · [Nederlands](../../nl/rules/tri_peaks.md) · [Español](../../es/rules/tri_peaks.md) · [čeština](../../cs/rules/tri_peaks.md) · [svenska](../../sv/rules/tri_peaks.md) · [Türkçe](../../tr/rules/tri_peaks.md) · [Bahasa Indonesia](../../id/rules/tri_peaks.md) · [Română](../../ro/rules/tri_peaks.md) · **简体中文** · [日本語](../../ja/rules/tri_peaks.md)

# 三峰纸牌

## 游戏目标

把三座山峰上的 28 张牌全部打到废牌堆上。

## 布局

- 28 张牌组成三座相互重叠的山峰，共四行，分别有 3、6、9、10 张牌。只有最下面一行开局时正面朝上；一张被压住的牌在压住它的两张牌都已移除后翻开。
- 一张牌作为废牌堆的起始牌；其余 23 张组成抽牌堆。没有基础牌堆，也不能重新发牌。

## 走法

- 当山峰上一张未被压住的正面朝上牌点数比废牌堆顶牌大 1 或小 1 时，可将其打到废牌堆上，不限花色：7 可以放到 6 或 8 上。
- K 和 A 视为相邻：K 可打到 A 上，A 也可打到 K 上。
- 每张打出的牌都会成为废牌堆的新顶牌，因此序列可以向上、向下或改变方向。
- 没有山峰牌可以接上时，翻抽牌堆的下一张牌到废牌堆。抽牌堆已空且没有牌可以接上时，就卡住了。

## 操作

- **左/右/上/下** — 移动光标。上、下键还可选择牌列中的一张牌。
- **Enter / Space** — 拿起光标下的牌，再在目标牌堆上按一次即可放下。
- **Esc** — 取消拿起的牌，或离开游戏。
- **s** — 从抽牌堆抽一张牌。
- **a** — 把光标下的牌送到最佳目标。
- **u / Ctrl+Z** — 撤销上一步走法。
- **h** — 高亮一个可以执行的走法。
- **w** — 让求解器判断：在已知所有牌的情况下，本局以及从这里继续能否获胜。

使用鼠标：点击一张牌，再点击目标；双击可把牌送到最佳目标；点击抽牌堆抽牌。

## 技巧

- 寻找能翻开山峰上背面朝上牌的长链条。
- 翻抽牌堆前，利用 K–A 相邻来连接高点数与低点数的序列。
- 卡住了？按 h 获取提示，或按 u 撤销一步。

## 规则选项

- **三峰 K 与 A**
  - 不相邻 — K 和 A 不相邻，因此不能绕回：只有 Q 能放到 K 上，只有 2 能放到 A 上。
