using System;
using System.Collections.Generic;
using System.Linq;
using Microsoft.UI;
using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using Microsoft.UI.Xaml.Controls.Primitives;

namespace UnoMarket;

sealed class Market : UserControl
{
  static readonly SolidColorBrush White = new(Colors.White);
  static readonly SolidColorBrush Transparent = new(Colors.Transparent);
  static SolidColorBrush Paint(uint rgb) => new(Windows.UI.Color.FromArgb(255, (byte)(rgb >> 16), (byte)(rgb >> 8), (byte)rgb));
  static readonly (string Name, int Group, string Unit, int Price)[] Products = [
  ("Blood orange", 1, "1 kg", 329),
    ("Sourdough", 2, "500 g", 450),
    ("Cold brew", 3, "330 ml", 375),
    ("Greek yogurt", 4, "250 g", 195),
    ("Pink Lady apple", 1, "1 kg", 285),
    ("Butter croissant", 2, "1 pc", 210),
    ("Sparkling water", 3, "1 L", 125),
    ("Fresh milk", 4, "1 L", 189),
    ("Blueberries", 1, "125 g", 395),
    ("Sesame bagel", 2, "1 pc", 185),
    ("Apple juice", 3, "750 ml", 345),
    ("Salted butter", 4, "250 g", 399),
    ("Banana", 1, "1 kg", 175),
    ("Rye bread", 2, "400 g", 295),
    ("Iced tea", 3, "330 ml", 275),
    ("Cheddar", 4, "200 g", 415),
    ("Strawberries", 1, "250 g", 395),
    ("Lemon cake", 2, "1 slice", 325),
    ("Ginger beer", 3, "330 ml", 280),
    ("Mozzarella", 4, "125 g", 240),
    ];
  static readonly string[] Groups = ["All", "Fruit", "Bakery", "Drinks", "Dairy"];
  static readonly Brush Ink = Paint(0x143c34), Lime = Paint(0xd4fa85), Muted = Paint(0x60766f);
  static readonly Brush[] Tints = [White, Paint(0xffdac7), Paint(0xffebae), Paint(0xcde6ff), Paint(0xdfd7fa)];
  const int Batch = 10000, HeightPerRow = 76;
  readonly SortedDictionary<int, int> cart = new();
  readonly Canvas rows = new() { VerticalAlignment = VerticalAlignment.Top };
  readonly ScrollViewer scroll = new() { HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled, VerticalScrollBarVisibility = ScrollBarVisibility.Auto };
  readonly TextBox search = new() { PlaceholderForeground = Muted, PlaceholderText = "Search products or SKU", FontSize = 16, Foreground = Ink, VerticalContentAlignment = VerticalAlignment.Center, BorderThickness = new(0), Background = White };
  readonly TextBlock title = Label("Market", 20, White), summary = Label(""), total = Label(""), empty = Label("");
  readonly StackPanel filters = new() { Spacing = 12 };
  readonly Button[] tabs = new Button[Groups.Length];
  readonly Button clearCart;
  readonly Dictionary<int, FrameworkElement> rendered = new();
  int[] matches = [];
  int group, length;
  bool review;

  static string Money(int cents) => FormattableString.Invariant($"${cents / 100m:F2}");
  static TextBlock Label(string text, double size = 16, Brush? color = null) => new()
  {
    Text = text,
    FontSize = size,
    Foreground = color ?? Ink,
    VerticalAlignment = VerticalAlignment.Center,
    TextTrimming = TextTrimming.CharacterEllipsis
  };
  static Grid Line(string columns, params FrameworkElement[] children)
  {
    var grid = new Grid();
    foreach (var column in columns.Split(','))
      grid.ColumnDefinitions.Add(new ColumnDefinition { Width = column switch {
        "*" => new GridLength(1, GridUnitType.Star),
        "Auto" => GridLength.Auto,
        _ => new GridLength(int.Parse(column))
      }});
    for (int i = 0; i < children.Length; i++) { Grid.SetColumn(children[i], i); grid.Children.Add(children[i]); }
    return grid;
  }
  static Button ActionButton(FrameworkElement label, Action action, Brush? bg = null, int radius = 8)
  {
    var b = new Button
    {
      Content = label,
      MinWidth = 0, MinHeight = 0,
      Background = bg ?? Transparent,
      Padding = new(0),
      BorderThickness = new(0),
      CornerRadius = new(radius),
      HorizontalAlignment = HorizontalAlignment.Stretch,
      VerticalAlignment = VerticalAlignment.Stretch,
      HorizontalContentAlignment = HorizontalAlignment.Center,
      VerticalContentAlignment = VerticalAlignment.Center
    };
    b.Click += (_, _) => action();
    return b;
  }

  public Market()
  {
    FontFamily = new FontFamily("ms-appx:///Assets/Fonts/IBMPlexSans-Regular.ttf#IBM Plex Sans");
    Background = White;
    RequestedTheme = ElementTheme.Light;
    var heading = Line("*,Auto", title, Label("UNO", 12, Lime));
    heading.Height = 32;
    var field = Line("*,60", search, ActionButton(Label("Clear", 14), () => search.Text = ""));
    filters.Children.Add(new Border { Background = White, CornerRadius = new(8), Height = 48, Padding = new(6, 2, 6, 2), Child = field });
    for (int i = 0; i < tabs.Length; i++)
    {
      int index = i;
      tabs[i] = ActionButton(Label(Groups[i], 14), () => { group = index; Refresh(); });
    }
    var categories = Line("*,*,*,*,*", tabs);
    categories.ColumnSpacing = 4;
    categories.Height = 40;
    filters.Children.Add(categories);
    var header = new Border { Background = Ink, Padding = new(16), Child = new StackPanel { Spacing = 12, Children = { heading, filters } } };
    clearCart = ActionButton(Label("Empty", 16, White), () => { cart.Clear(); Refresh(); });
    clearCart.Width = 68;
    var basket = ActionButton(Line("*,Auto", summary, total), () => { review = !review; Refresh(); }, Lime);
    basket.HorizontalContentAlignment = HorizontalAlignment.Stretch;
    basket.Padding = new(16, 0, 16, 0);
    var footer = new Border { Background = Ink, Padding = new(12), Child = Line("Auto,*", clearCart, basket) };
    scroll.Content = rows;
    empty.HorizontalAlignment = HorizontalAlignment.Center;
    var body = new Grid { Children = { scroll, empty } };
    var root = new Grid { RowDefinitions = { new RowDefinition { Height = GridLength.Auto }, new RowDefinition { Height = new GridLength(1, GridUnitType.Star) }, new RowDefinition { Height = new GridLength(76) } }, Children = { header, body, footer } };
    Grid.SetRow(body, 1); Grid.SetRow(footer, 2);
    Content = root;
    search.TextChanged += (_, _) => Refresh();
    scroll.ViewChanged += (_, _) => RenderRows();
    scroll.SizeChanged += (_, _) => RenderRows();
    Refresh();
  }

  void Refresh(bool reset = true)
  {
    title.Text = review ? "Your basket" : "Market";
    filters.Visibility = review ? Visibility.Collapsed : Visibility.Visible;
    clearCart.Visibility = review ? Visibility.Visible : Visibility.Collapsed;
    for (int i = 0; i < tabs.Length; i++)
    {
      tabs[i].Background = i == group ? Lime : Paint(0x275248);
      ((TextBlock)tabs[i].Content!).Foreground = i == group ? Ink : White;
    }
    string q = search.Text?.Trim() ?? "";
    bool InGroup(int id) => group == 0 || Products[id % Products.Length].Group == group;
    if (review) matches = cart.Keys.ToArray();
    else if (int.TryParse(q.TrimStart('#'), out int sku)) matches = sku > 0 && InGroup(sku - 1) ? [sku - 1] : [];
    else matches = Enumerable.Range(0, Products.Length).Where(i => InGroup(i) && Products[i].Name.Contains(q, StringComparison.OrdinalIgnoreCase)).ToArray();
    length = review || matches.Length == 0 || int.TryParse(q.TrimStart('#'), out _) ? matches.Length : Batch;
    empty.Visibility = length == 0 ? Visibility.Visible : Visibility.Collapsed;
    empty.Text = review ? "Your basket is empty" : "No products found";
    if (reset) scroll.ChangeView(null, 0, null, true);
    rows.Children.Clear(); rendered.Clear();
    UpdateTotals();
    RenderRows();
  }

  void UpdateTotals()
  {
    summary.Text = (review ? "Back to products" : "View basket") + "  ·  " + cart.Values.Sum();
    total.Text = Money(cart.Sum(e => Products[e.Key % Products.Length].Price * e.Value));
  }

  void RenderRows()
  {
    int top = Math.Max(0, (int)(scroll.VerticalOffset / HeightPerRow));
    if (!review && length >= Batch && top + 40 >= length) length += Batch;
    rows.Height = (double)length * HeightPerRow;
    int start = Math.Max(0, top - 5), end = Math.Min(length, top + (int)Math.Ceiling(scroll.ActualHeight / HeightPerRow) + 6);
    foreach (int i in rendered.Keys.Where(i => i < start || i >= end).ToArray())
    {
      rows.Children.Remove(rendered[i]); rendered.Remove(i);
    }
    for (int i = start; i < end; i++)
    {
      if (!rendered.TryGetValue(i, out var row))
      {
        int id = matches[i % matches.Length] + i / matches.Length * Products.Length;
        rendered[i] = row = ProductRow(i, id);
        Canvas.SetTop(row, i * HeightPerRow);
        rows.Children.Add(row);
      }
      row.Width = scroll.ActualWidth;
    }
  }

  FrameworkElement ProductRow(int index, int id)
  {
    var (name, category, unit, price) = Products[id % Products.Length];
    int qty = cart.GetValueOrDefault(id);
    void Change(int delta)
    {
      int next = cart.GetValueOrDefault(id) + delta;
      if (next == 0) cart.Remove(id); else cart[id] = next;
      if (review && next == 0) { Refresh(false); return; }
      if (rendered.Remove(index, out var old)) rows.Children.Remove(old);
      UpdateTotals(); RenderRows();
    }
    var icon = Label(name[..2].ToUpperInvariant(), 18);
    icon.HorizontalAlignment = HorizontalAlignment.Center;
    var badge = new Border { Child = icon, Background = Tints[category], Height = 42, Width = 42, CornerRadius = new(8) };
    var info = new StackPanel { VerticalAlignment = VerticalAlignment.Center, Children = { Label(name), Label($"#{id + 1:D6}  ·  {unit}", 12, Muted) } };
    var details = Line("42,*,Auto", badge, info, Label(Money(price), 14));
    details.ColumnSpacing = 12;
    var add = ActionButton(details, () => Change(1));
    add.HorizontalContentAlignment = HorizontalAlignment.Stretch;
    var plus = ActionButton(Label("+", 20, Lime), () => Change(1), Ink, 22);
    plus.Height = 44;
    var minus = ActionButton(Label("-", 20), () => Change(-1), Paint(0xe0ece3), 22);
    minus.Height = 44;
    var line = qty == 0 ? Line("*,44", add, plus) : Line("*,44,Auto,44", add, minus, Label(qty.ToString()), plus);
    line.ColumnSpacing = 12;
    return new Border { Child = line, Height = HeightPerRow, Padding = new(16, 0, 16, 0), Background = qty > 0 ? Paint(0xf3faeb) : White, BorderThickness = new(0, 0, 0, 1), BorderBrush = Paint(0xe4ebe6) };
  }
}
