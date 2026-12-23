[English (US)](../../rules/pyramid.md) · [Polski](../../pl/rules/pyramid.md) · [Deutsch](../../de/rules/pyramid.md) · [Français](../../fr/rules/pyramid.md) · [Italiano](../../it/rules/pyramid.md) · [Português (Brasil)](../../pt-br/rules/pyramid.md) · [Українська](../../uk/rules/pyramid.md) · [Nederlands](../../nl/rules/pyramid.md) · [Español](../../es/rules/pyramid.md) · [čeština](../../cs/rules/pyramid.md) · [svenska](../../sv/rules/pyramid.md) · [Türkçe](../../tr/rules/pyramid.md) · [Bahasa Indonesia](../../id/rules/pyramid.md) · [Română](../../ro/rules/pyramid.md) · **简体中文** · [日本語](../../ja/rules/pyramid.md)

# 金字塔

## 游戏目标

将两张点数之和为 13 的牌配对移除。K 单独算作 13。

## 布局

- 28 张牌组成七行的金字塔。一张牌只有在压住它的两张牌都已移除后才可用。
- 其余 24 张牌组成抽牌堆。从中抽出的牌进入废牌堆。
- 点数：A 为 1，J 为 11，Q 为 12，K 为 13，其余牌按牌面数字计算。
- 休闲模式允许抽牌堆翻 3 轮，清空金字塔即获胜。经典模式允许抽牌堆翻 1 轮，移除全部 52 张牌即获胜。

## 走法

- 可用牌包括金字塔中未被压住的牌、抽牌堆顶牌和废牌堆顶牌。
- 选中一张可用牌，再选中第二张可用牌，使两者点数之和为 13。两张牌都会被移除。
- 可用的 K 可以单独移除：直接选中它即可。
- 没有可配对的牌时，从抽牌堆抽牌。

## 操作

- **左/右/上/下** — 移动光标。上、下键还可选择牌列中的一张牌。
- **Enter / Space** — 选中一张可用牌，再选中第二张可用牌，将两张牌成对移除。
- **Esc** — 取消拿起的牌，或离开游戏。
- **s** — 从抽牌堆抽一张牌。
- **a** — 把光标下的牌送到最佳目标。
- **e** — 无需移动光标，在任意位置都可将废牌堆顶牌送到其最佳目标。
- **u / Ctrl+Z** — 撤销上一步走法。
- **h** — 高亮一个可以执行的走法。
- **w** — 让求解器判断：在已知所有牌的情况下，本局以及从这里继续能否获胜。

使用鼠标：点击一张牌，再点击目标；双击可把牌送到最佳目标；点击抽牌堆抽牌。

## 技巧

- 先清理下面几行，让金字塔中更多牌变为可用。
- 移除一张牌前，先确认它的配对牌不是另一对所需的牌。
- 按 h 查看可用的配对或抽牌。
