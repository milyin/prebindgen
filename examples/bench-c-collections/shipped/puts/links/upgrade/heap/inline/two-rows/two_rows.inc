    size_t i = 0;
    for (; len - i >= 2; i += 2) {
        c->sum += (i + 1) * read_row(&rows[i]);
        OBSERVE(c->sum);
        c->sum += (i + 2) * read_row(&rows[i + 1]);
        OBSERVE(c->sum);
    }
    if (i < len) {
        c->sum += (i + 1) * read_row(&rows[i]);
        OBSERVE(c->sum);
    }
