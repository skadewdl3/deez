from deez import jit


@jit
def example(x):
    if x > 10:
        y = x * 2
    else:
        y = x + 5
    return y
