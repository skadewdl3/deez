import dis


def x(a, b):
    return a[b]


print(dis.dis(x.__code__))
