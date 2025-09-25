# arXiv Submission: EDVAC and Von Neumann Architecture-Based Digital Computing System

## Files Description

- `paper.tex`: Main LaTeX source file
- `references.bib`: Bibliography database
- `00README.md`: This file (submission instructions)

## Compilation Instructions

To compile this paper locally:

1. Ensure you have a LaTeX distribution installed (TeX Live, MiKTeX, etc.)
2. Run the following commands:
   ```
   pdflatex paper.tex
   bibtex paper
   pdflatex paper.tex
   pdflatex paper.tex
   ```

## arXiv Classification

Primary Category: cs.AR (Computer Architecture)
Secondary Categories: cs.DC (Distributed Computing), cs.PF (Performance)

## Abstract

This paper presents a modern digital computing system architecture that builds upon the foundational principles of EDVAC (Electronic Discrete Variable Automatic Computer) and Von Neumann architecture, while incorporating contemporary concepts such as data flow execution, heterogeneous computing tiles, and small-world network topologies. The proposed system maintains the sequential execution model of Von Neumann machines as its core, but enhances it with data flow DAG (Directed Acyclic Graph) runtime for task-level parallelism and memoization.

The architecture features a ring-tree topology with small-world shortcuts, heterogeneous computing tiles (CPU, GPU, CGRA/FPGA, and PIM), and content-addressable caching for redundancy elimination. Through critical path scheduling, NUMA-aware placement, and proximity computing, the system achieves significant performance improvements while maintaining implementation feasibility with current hardware components.

We demonstrate that this approach can reduce average hop counts by 30-70%, eliminate 10-40% of redundant computations through memoization, and provide 2-5x overall performance improvements for general DAG pipelines, with potential for even greater gains in data-intensive workloads.

## Keywords

digital computing systems, Von Neumann architecture, data flow computing, small-world networks, heterogeneous computing, high-performance computing

## Contact Information

Jun Kawasaki
Email: jun784@junkawasaki.com
root@junkawasaki.com

## License

This work is licensed under the Apache License 2.0. See [LICENSE](LICENSE) for the full license text.

## Version History

- v1.0: Initial submission
