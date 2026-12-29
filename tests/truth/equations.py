"""Writes 5,000 equations whose solutions are known, because each one is built from them."""

import random
import sys
from decimal import Decimal as D, getcontext
from fractions import Fraction as Q

getcontext().prec = 60
random.seed(20261228)
lines = []
seen = set()


def dec(value):
    if isinstance(value, Q):
        value = D(value.numerator) / D(value.denominator)
    text = format(+value, "f") if abs(value) < D(10) ** 40 and (value == 0 or abs(value) > D(10) ** -40) else str(value)
    return (text.rstrip("0").rstrip(".") if "." in text else text) or "0"


def num(value):
    value = Q(value)
    if value.denominator == 1:
        return str(value.numerator)
    bottom = value.denominator
    while bottom % 2 == 0:
        bottom //= 2
    while bottom % 5 == 0:
        bottom //= 5
    if bottom == 1 and random.random() < 0.6:
        return dec(value)
    sign = "-" if value < 0 else ""
    return f"{sign}({abs(value.numerator)}/{value.denominator})"


def term(factor, name, first=False):
    factor = Q(factor)
    if factor == 0:
        return "" if not first else "0"
    sign = "-" if factor < 0 else ("" if first else "+")
    size = abs(factor)
    if name == "":
        return f"{sign}{num(size)}"
    return f"{sign}{'' if size == 1 else num(size)}{name}"


def poly(factors, name="x"):
    text = ""
    for degree in range(len(factors) - 1, -1, -1):
        part = {0: "", 1: name}.get(degree, f"{name}^{degree}")
        text += term(factors[degree], part, first=text == "") if factors[degree] else ""
    return text or "0"


def times(one, two):
    result = [Q(0)] * (len(one) + len(two) - 1)
    for n, a in enumerate(one):
        for m, b in enumerate(two):
            result[n + m] += a * b
    return result


def add(kind, rows, wanted):
    key = (rows,)
    if key in seen:
        return False
    seen.add(key)
    lines.append(f"{kind}\t{rows}\t{wanted}")
    return True


def roots(values, name="x"):
    unique = sorted({D(v.numerator) / D(v.denominator) if isinstance(v, Q) else v for v in values})
    return f"{name}=" + ",".join(dec(v) for v in unique) if unique else "NoSolution"


def fill(kind, count, make):
    done = 0
    tries = 0
    while done < count:
        tries += 1
        if tries > count * 60:
            sys.exit(f"{kind}: only {done}")
        made = make()
        if made and add(kind, *made):
            done += 1


def whole(low, high, zero=True):
    while True:
        value = random.randint(low, high)
        if value or zero:
            return value


def part(size=12, bottom=9):
    return Q(whole(-size, size), random.randint(1, bottom))


def letter():
    return random.choice("xxxxxxxxxxtnkabmpqrsuvwzTAH")


def line():
    r, a, c, d = part(40), whole(-15, 15, False), whole(-15, 15), part()
    if a == c:
        return None
    b = c * r + d - a * r
    n = letter()
    left, right = poly([b, Q(a)], n), poly([d, Q(c)], n)
    if n not in left:
        return None
    if random.random() < 0.3:
        left = f"{num(Q(a))}({poly([b / a, Q(1)], n)})"
    return f"{left}={right}", roots([r], n)


fill("linear", 450, line)


def square():
    way = random.random()
    a = Q(whole(-6, 6, False))
    if way < 0.45:
        r, s = part(20, 6), part(20, 6)
        factors = [a * r * s, -a * (r + s), a]
        found = [r, s]
    elif way < 0.8:
        b, c = Q(whole(-20, 20)), Q(whole(-20, 20))
        factors = [c, b, a]
        inside = b * b - 4 * a * c
        if inside < 0:
            found = []
        else:
            size = (D(inside.numerator) / D(inside.denominator)).sqrt()
            under = D(2 * a.numerator) / D(a.denominator)
            found = [(-D(b.numerator) - size) / under, (-D(b.numerator) + size) / under]
            if inside == 0:
                found = [-b / (2 * a)]
    else:
        p, q = part(9, 5), abs(part(9, 5))
        if q == 0:
            return None
        factors = [a * (p * p + q), -2 * a * p, a]
        found = []
    move = [part(8), Q(whole(-5, 5)), Q(whole(-3, 3))] if random.random() < 0.4 else [Q(0)] * 3
    n = letter()
    left, right = poly([x + y for x, y in zip(factors, move)], n), poly(move, n)
    return f"{left}={right}", roots(found, n)


fill("quadratic", 500, square)


def product_form():
    count = random.randint(2, 6)
    values = [part(12, 4) for _ in range(count)]
    text = "".join(f"({poly([-v, Q(1)])}){random.choice(['', '', '', '^2', '^3'])}" for v in values)
    return f"{text}=0", roots(values)


fill("factored", 200, product_form)


def higher():
    values = [part(9, random.choice([1, 1, 2, 3])) for _ in range(random.randint(1, 6))]
    factors = [Q(whole(-3, 3, False))]
    for value in values:
        factors = times(factors, [-value, Q(1)])
    for _ in range(random.randint(0, 2)):
        p, q = Q(whole(-4, 4)), Q(random.randint(1, 9))
        factors = times(factors, [p * p + q, -2 * p, Q(1)])
    if len(factors) < 4:
        return None
    return f"{poly(factors)}=0", roots(values)


fill("polynomial", 400, higher)


def close():
    r = part(5, 7)
    values = [r, r + Q(random.randint(1, 9), 10 ** random.randint(9, 11))]
    factors = times([-values[0], Q(1)], [-values[1], Q(1)])
    text = "+".join(f"({factors[n].numerator}/{factors[n].denominator}){['', 'x', 'x^2'][n]}" for n in (2, 1, 0))
    return f"{text}=0", roots(values)


fill("close pairs", 60, close)


def long():
    degree = random.choice([10, 15, 20, 30, 40])
    values = random.sample(range(-40, 41), degree)
    factors = [Q(1)]
    for value in values:
        factors = times(factors, [Q(-value), Q(1)])
    return f"{poly(factors)}=0", roots([Q(v) for v in values])


fill("many roots", 40, long)


def pure():
    n = random.randint(2, 12)
    c = Q(random.randint(1, 400), random.randint(1, 9)) * random.choice([1, 1, -1])
    if n % 2 == 0 and c < 0:
        return f"x^{n}={num(c)}", "NoSolution"
    size = (abs(D(c.numerator)) / D(c.denominator)).ln() / n
    value = size.exp().quantize(D(10) ** -45)
    exact = round(value)
    if abs(value - exact) < D(10) ** -40:
        value = D(exact)
    return f"x^{n}={num(c)}", roots([value, -value] if n % 2 == 0 else [value if c > 0 else -value])


fill("pure powers", 150, pure)


def ratio():
    way = random.randint(0, 2)
    p, q, c = Q(whole(-9, 9)), Q(whole(-9, 9)), part(9, 4)
    if way == 0:
        if p == q or c == 1:
            return None
        return f"(x{term(p, '')})/(x{term(q, '')})={num(c)}", roots([(c * q - p) / (1 - c)])
    if way == 1:
        r = Q(whole(-9, 9))
        if p == r:
            return None
        return f"((x{term(-p, '')})(x{term(-r, '')}))/(x{term(-p, '')})=0", roots([r])
    r, s = part(9, 3), part(9, 3)
    if r == 0 or s == 0 or r == -s:
        return None
    return f"{num(r * s)}/x={num(r + s)}-x", roots([r, s])


fill("fractions", 250, ratio)


def radical():
    way = random.randint(0, 4)
    if way == 0:
        a, c, r = Q(whole(-6, 6, False)), Q(whole(-4, 4, False)), Q(whole(-12, 12))
        height = Q(random.randint(0, 12))
        d, b = height - c * r, height * height - a * r
        found = [r]
        other = (a - 2 * c * d) / (c * c) - r
        if c * other + d >= 0:
            found.append(other)
        inside, right = poly([b, a]), poly([d, c])
        return f"√({inside})={right}", roots(found)
    if way == 1:
        a, c = Q(whole(-6, 6, False)), Q(random.randint(0, 15), random.randint(1, 3))
        b = Q(whole(-20, 20))
        return f"√({poly([b, a])})={num(c)}", roots([(c * c - b) / a])
    if way == 2:
        a, b = Q(whole(-6, 6, False)), Q(whole(-20, 20))
        return f"√({poly([b, a])})={whole(-20, -1)}", "NoSolution"
    if way == 3:
        r, p, q = whole(-9, 9), random.randint(0, 9), random.randint(0, 9)
        if p + q == 0:
            return None
        a, b = p * p - r, q * q - r
        return f"√(x{term(Q(a), '')})+√(x{term(Q(b), '')})={p + q}", roots([Q(r)])
    c, a, b = Q(whole(-9, 9)), Q(whole(-6, 6, False)), Q(whole(-20, 20))
    return f"cbrt({poly([b, a])})={num(c)}", roots([(c**3 - b) / a])


fill("roots", 300, radical)


def size():
    way = random.randint(0, 3)
    a, b, c = Q(whole(-9, 9, False)), Q(whole(-20, 20)), Q(random.randint(0, 25), random.randint(1, 3))
    if way == 0:
        return f"|{poly([b, a])}|={num(c)}", roots([(c - b) / a, (-c - b) / a])
    if way == 1:
        return f"|{poly([b, a])}|={whole(-20, -1)}", "NoSolution"
    if way == 2:
        d, e = Q(whole(-9, 9)), Q(whole(-20, 20))
        found = []
        for sign in (1, -1):
            if a != sign * d:
                x = (sign * e - b) / (a - sign * d)
                if d * x + e >= 0:
                    found.append(x)
            elif b == sign * e:
                return None
        return f"|{poly([b, a])}|={poly([e, d])}", roots(found)
    d, e = Q(whole(-9, 9, False)), Q(whole(-20, 20))
    if abs(a) == abs(d):
        return None
    return f"|{poly([b, a])}|=|{poly([e, d])}|", roots([(e - b) / (a - d), (-e - b) / (a + d)])


fill("absolute values", 250, size)


def ln(value):
    value = Q(value)
    return (D(value.numerator) / D(value.denominator)).ln()


def near(value):
    exact = value.quantize(D(1)) if abs(value) < D(10) ** 20 else value
    return exact if abs(value - exact) < D(10) ** -40 else value


def growth():
    way = random.randint(0, 6)
    a, b = Q(whole(-5, 5, False)), Q(whole(-9, 9))
    if way == 0:
        base = random.choice([2, 3, 4, 5, 6, 7, 10, 12])
        c = Q(random.randint(1, 500), random.randint(1, 5))
        return f"{base}^({poly([b, a])})={num(c)}", roots([near((ln(c) / ln(base) - D(b.numerator)) / D(a.numerator) * 1)])
    if way == 1:
        c = Q(random.randint(1, 500), random.randint(1, 5))
        return f"e^({poly([b, a])})={num(c)}", roots([(ln(c) - D(b.numerator)) / D(a.numerator)])
    if way == 2:
        return f"{random.choice(['e', '2', '7'])}^({poly([b, a])})={random.choice([0, -1, -5, -12])}", "NoSolution"
    if way == 3:
        p, q = Q(whole(-9, 9)), Q(whole(-9, 9))
        text = f"e^(2x){term(-(p + q), 'e^x')}{term(p * q, '')}=0"
        return text, roots([ln(v) for v in {p, q} if v > 0])
    if way == 4:
        base, n = random.choice([2, 3, 5]), random.randint(1, 5)
        m, r = random.randint(1, 5), part(9, 4)
        if n == m:
            return None
        shift = (n - m) * r
        if shift.denominator != 1:
            return None
        return f"{base**n}^x={base**m}^x·{base}^({shift.numerator})", roots([r])
    if way == 5:
        p, q = random.sample([2, 3, 5, 6, 7, 10, 11], 2)
        k = whole(-6, 6, False)
        return f"{p}^x={q}^(x{term(Q(k), '')})", roots([D(k) * ln(q) / (ln(p) - ln(q))])
    start, rate, years, goal = random.randint(1, 90) * 100, random.randint(1, 12), 12, random.randint(100, 300) * 100
    step = Q(1) + Q(rate, 1200)
    return f"{start}(1+{dec(Q(rate, 100))}/12)^(12t)={goal}", roots([ln(Q(goal, start)) / (12 * ln(step))], "t")


fill("exponentials", 300, growth)


def logarithm():
    way = random.randint(0, 4)
    a, b = Q(whole(-6, 6, False)), Q(whole(-15, 15))
    if way == 0:
        c = random.randint(-4, 6)
        return f"ln({poly([b, a])})={c}", roots([(D(c).exp() - D(b.numerator)) / D(a.numerator)])
    if way == 1:
        c = random.randint(-3, 6)
        return f"log({poly([b, a])})={c}", roots([(Q(10) ** c - b) / a])
    if way == 2:
        base, c = random.choice([2, 3, 4, 5, 7]), random.randint(-3, 6)
        return f"\\log_{{{base}}}\\left({poly([b, a])}\\right)={c}", roots([(Q(base) ** c - b) / a])
    if way == 3:
        r, s = random.randint(1, 15), random.randint(-9, 9)
        if s == 0 or r - s <= 0:
            return None
        value = Q(r * (r - s))
        return f"ln(x)+ln(x{term(Q(-s), '')})=ln({num(value)})", roots([Q(r)])
    p, q = random.randint(-6, 6), random.randint(-6, 6)
    return f"(ln(x))^2{term(Q(-(p + q)), 'ln(x)')}{term(Q(p * q), '')}=0", roots([D(p).exp(), D(q).exp()])


fill("logarithms", 300, logarithm)


def monotone():
    """The left side only rises, so the known root is the only one."""
    r = random.choice([Q(whole(-6, 6)), part(12, 4)])
    pieces = [
        ("e^x", f"e^({num(r)})"),
        ("x^3", num(r**3)),
        ("2x", num(2 * r)),
        ("x^5", num(r**5)),
        ("arctan(x)", f"arctan({num(r)})"),
        ("2^x", f"2^({num(r)})"),
        ("sinh(x)", f"sinh({num(r)})"),
        ("tanh(x)", f"tanh({num(r)})"),
        ("x+sin(x)/2", f"{num(r)}+sin({num(r)})/2"),
        ("3x-cos(x)", f"{num(3 * r)}-cos({num(r)})"),
    ]
    if r > 0:
        pieces += [("ln(x)", f"ln({num(r)})"), ("√x", f"√({num(r)})")]
    chosen = random.sample(pieces, random.randint(2, 3))
    left = "+".join(left for left, _ in chosen)
    right = "+".join(f"({right})" for _, right in chosen)
    return f"{left}={right}", roots([r])


fill("mixed, one root", 350, monotone)


def bowl():
    """The left side has one lowest point, so there are at most two roots, and both are known."""
    r = Q(random.randint(1, 6))
    kinds = [
        ("cosh(x)", f"cosh({r})"),
        ("x^2", num(r * r)),
        ("x^4", num(r**4)),
        ("e^(x^2/20)", f"e^({num(r * r / 20)})"),
        ("|x|", num(r)),
        ("x^2-cos(x)", f"{num(r * r)}-cos({r})"),
    ]
    chosen = random.sample(kinds, 2)
    return f"{chosen[0][0]}+{chosen[1][0]}={chosen[0][1]}+{chosen[1][1]}", roots([r, -r])


fill("mixed, two roots", 15, bowl)


def waves():
    way = random.randint(0, 6)
    a, b = random.randint(1, 12), whole(-9, 9)
    inner = f"{'' if a == 1 else a}x{term(Q(b), '')}"
    f = random.choice(["sin", "cos"])
    if way == 0:
        c = Q(whole(-9, 9), random.randint(1, 9))
        return f"{f}({inner})={num(c)}", "Endless" if abs(c) <= 1 else "NoSolution"
    if way == 1:
        return f"tan({inner})={num(part())}", "Endless"
    if way == 2:
        p, q = Q(whole(-6, 6), 3), Q(whole(-6, 6), 3)
        text = f"({f}({inner}))^2{term(-(p + q), f'{f}({inner})')}{term(p * q, '')}=0"
        return text, "Endless" if min(abs(p), abs(q)) <= 1 else "NoSolution"
    if way == 3:
        p, q, c = whole(-9, 9, False), whole(-9, 9, False), whole(-14, 14)
        return f"{term(Q(p), 'sin(x)', True)}{term(Q(q), 'cos(x)')}={c}", "Endless" if c * c <= p * p + q * q else "NoSolution"
    if way == 4:
        n, c = random.randint(2, 5), whole(-3, 3)
        good = {0: True, 2: True, -2: True}.get(c, abs(c) < 2)
        if abs(c) == 1:
            return None
        text = f"cos({n}x)+cos({n * 2}x)={c}"
        return text, "Endless" if good and c != -2 else "NoSolution"
    if way == 5:
        return f"sin({a}x)={random.choice(['π', 'e', '√2', '2^(1/3)'])}", "NoSolution"
    c = Q(random.randint(0, 20), random.randint(1, 9))
    return f"|{f}({inner})|={num(c)}", "Endless" if c <= 1 else "NoSolution"


fill("waves", 350, waves)


def same():
    a, b, n = part(9, 3), part(9, 3), random.randint(1, 9)
    x = "x"
    return random.choice(
        [
            (f"(x{term(a, '')})^2=x^2{term(2 * a, 'x')}{term(a * a, '')}", "EveryNumber"),
            (f"(x{term(a, '')})(x{term(-a, '')})=x^2{term(-a * a, '')}", "EveryNumber"),
            (f"{num(a)}(x{term(b, '')})={term(a, 'x', True)}{term(a * b, '')}", "EveryNumber") if a else (f"x+{n}=x+{n}", "EveryNumber"),
            (f"sin({n}x)^2+cos({n}x)^2=1", "EveryNumber"),
            (f"sin({2 * n}x)=2sin({n}x)cos({n}x)", "EveryNumber"),
            (f"cos({2 * n}x)=1-2sin({n}x)^2", "EveryNumber"),
            (f"cos({2 * n}x)=2cos({n}x)^2-1", "EveryNumber"),
            (f"e^(x{term(Q(n), '')})=e^x·e^{n}", "EveryNumber"),
            (f"(x+{n})^3=x^3+{3 * n}x^2+{3 * n * n}x+{n**3}", "EveryNumber"),
            (f"|{n}x|={n}|x|", "EveryNumber"),
            (f"√(x^2+{n})^2=x^2+{n}", "EveryNumber"),
            (f"4^({n}x)=2^({2 * n}x)", "EveryNumber"),
            (f"sin({n}x+π)=-sin({n}x)", "EveryNumber"),
            (f"cos({n}x-π/2)=sin({n}x)", "EveryNumber"),
        ]
    )


fill("always equal", 200, same)


def never():
    a, b, n = part(9, 3), part(9, 3), random.randint(1, 9)
    return random.choice(
        [
            (f"x{term(a, '')}=x{term(b, '')}", "NoSolution") if a != b else None,
            (f"x^2+{n}=0", "NoSolution"),
            (f"x^4+x^2+{n}=0", "NoSolution"),
            (f"{n}/x=0", "NoSolution"),
            (f"√(x)+{n}=0", "NoSolution"),
            (f"|x|+x^2={-n}", "NoSolution"),
            (f"{n}^x+{n}=0", "NoSolution"),
            (f"√(x-{n})+√({-n}-x)=1", "NoSolution"),
            (f"e^x=-x^2-{n}", "NoSolution"),
            (f"cosh(x)=1/{n + 1}", "NoSolution"),
            (f"tanh(x)={n}", "NoSolution"),
            (f"arctan(x)={n + 1}", "NoSolution"),
            (f"ln(x-{n})+ln({n}-x)=0", "NoSolution"),
            (f"x^6+{n}x^2+{n}=0", "NoSolution"),
            (f"e^x+e^(-x)=1/{n}", "NoSolution"),
        ]
    )


fill("no solution", 100, never)


def stretches(parts):
    return " or ".join(
        ("none" if low is None else ("=" if low[1] else "!") + dec(low[0]))
        + " "
        + ("none" if high is None else ("=" if high[1] else "!") + dec(high[0]))
        for low, high in parts
    )


def unequal():
    sign = random.choice(["<", ">", "≤", "≥"])
    own, less = sign in "≤≥", sign in "<≤"
    way = random.randint(0, 4)
    if way == 0:
        a, r, c = Q(whole(-9, 9, False)), part(20, 6), part(9)
        up = (a > 0) != less
        end = (r, own)
        return f"{poly([c - a * r, a])}{sign}{num(c)}", stretches([(end, None) if up else (None, end)])
    if way in (1, 2):
        r, s = sorted([part(12, 4), part(12, 4)])
        a = Q(whole(-4, 4, False))
        if r == s:
            return None
        inside = (a > 0) == less
        found = [((r, own), (s, own))] if inside else [(None, (r, own)), ((s, own), None)]
        return f"{poly([a * r * s, -a * (r + s), a])}{sign}0", stretches(found)
    if way == 3:
        a, b, c = Q(random.randint(1, 9)), Q(whole(-20, 20)), Q(random.randint(1, 25))
        low, high = (-c - b) / a, (c - b) / a
        found = [((low, own), (high, own))] if less else [(None, (low, own)), ((high, own), None)]
        return f"|{poly([b, a])}|{sign}{num(c)}", stretches(found)
    p, q = Q(whole(-9, 9)), Q(whole(-9, 9))
    if p == q:
        return None
    low, high = sorted([p, q])
    top = low == p
    first = (low, own and top)
    second = (high, own and not top)
    found = [(first, second)] if less else [(None, first), (second, None)]
    return f"(x{term(-p, '')})/(x{term(-q, '')}){sign}0", stretches(found)


fill("inequalities", 350, unequal)


def system():
    way = random.random()
    if way < 0.6:
        names = random.choice([["x", "y"], ["x", "y"], ["a", "b"], ["x", "y", "z"], ["a", "b", "c", "d"]])
        values = [part(9, 3) for _ in names]
        rows = []
        table = []
        for _ in names:
            factors = [whole(-6, 6) for _ in names]
            table.append([Q(f) for f in factors])
            total = sum((f * v for f, v in zip(factors, values)), Q(0))
            text = ""
            for factor, name in zip(factors, names):
                text += term(Q(factor), name, first=text == "") if factor else ""
            if sum(f != 0 for f in factors) < 2:
                return None
            rows.append(f"{text}={num(total)}")
        size = [row[:] for row in table]
        for n in range(len(names)):
            pivot = next((m for m in range(n, len(names)) if size[m][n]), None)
            if pivot is None:
                return None
            size[n], size[pivot] = size[pivot], size[n]
            for m in range(n + 1, len(names)):
                by = size[m][n] / size[n][n]
                size[m] = [x - by * y for x, y in zip(size[m], size[n])]
        used = [set(name for f, name in zip(row, names) if f) for row in table]
        for count in range(1, len(names)):
            if any(len(set().union(*(used[k] for k in range(len(names)) if mask >> k & 1))) <= bin(mask).count("1") for mask in range(1, 1 << len(names)) if bin(mask).count("1") == count):
                return None
        return " ; ".join(rows), "|".join(f"{n}={dec(v)}" for n, v in zip(names, values))
    if way < 0.8:
        p, q, r = whole(-6, 6), whole(-6, 6), whole(-6, 6)
        s = whole(-6, 6)
        if p == r:
            return None
        pairs = sorted([(Q(p), Q(q)), (Q(r), Q(s))])
        slope = Q(s - q, r - p)
        if slope == 0:
            return None
        cx, cy = 0, Q(0)
        mid_x, mid_y = Q(p + r, 2), Q(q + s, 2)
        k = whole(-3, 3)
        cx, cy = mid_x + k * Q(s - q), mid_y - k * Q(r - p)
        radius = (p - cx) ** 2 + (q - cy) ** 2
        start = q - slope * p
        rows = f"(x{term(-cx, '')})^2+(y{term(-cy, '')})^2={num(radius)} ; {term(slope, 'x', True)}-y={num(-start)}"
        return rows, "x=" + ",".join(dec(x) for x, _ in pairs) + "|y=" + ",".join(dec(y) for _, y in pairs)
    p, q = whole(-9, 9, False), whole(-9, 9, False)
    if p == q:
        return None
    pairs = sorted([(Q(p), Q(q)), (Q(q), Q(p))])
    return f"x+y={p + q} ; xy={p * q}", "x=" + ",".join(dec(x) for x, _ in pairs) + "|y=" + ",".join(dec(y) for _, y in pairs)


fill("systems", 429, system)

for rows, wanted in [
    ("cos(x)+cos(√2x)=2", "x=0"),
    ("sin(1/x)=0", "Endless"),
    ("sin(x^2)=0", "Endless"),
    ("sin(e^x)=0", "Endless"),
    ("cos(x)=1", "Endless"),
    ("e^x=x+1", "x=0"),
]:
    add("difficult ones", rows, wanted)

random.shuffle(lines)
if len(lines) != 5000:
    sys.exit(f"{len(lines)} equations")
print("\n".join(lines))
