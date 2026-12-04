import 'package:flutter/material.dart';

import '../theme.dart';

/// The Segue symbol (two offset slabs), drawn from `symbol-small.svg`.
class SegueMark extends StatelessWidget {
  const SegueMark({super.key, this.size = 28});
  final double size;

  @override
  Widget build(BuildContext context) => SizedBox(
    width: size * 102 / 96,
    height: size,
    child: CustomPaint(painter: _MarkPainter()),
  );
}

class _MarkPainter extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    canvas.scale(size.width / 102, size.height / 96);
    canvas.translate(-8, 5);
    final paint = Paint()..color = SegueColors.violet;
    final top = Path()
      ..moveTo(14, 34 - 2.5)
      ..quadraticBezierTo(14, 25 - 2.5, 23, 21 - 2.5)
      ..lineTo(70, 2 - 2.5)
      ..quadraticBezierTo(82, -3 - 2.5, 82, 10 - 2.5)
      ..lineTo(82, 24 - 2.5)
      ..quadraticBezierTo(82, 33 - 2.5, 73, 37 - 2.5)
      ..lineTo(26, 56 - 2.5)
      ..quadraticBezierTo(14, 61 - 2.5, 14, 48 - 2.5)
      ..close();
    final bottom = Path()
      ..moveTo(36, 62 + 2.5)
      ..quadraticBezierTo(36, 53 + 2.5, 45, 49 + 2.5)
      ..lineTo(92, 30 + 2.5)
      ..quadraticBezierTo(104, 25 + 2.5, 104, 38 + 2.5)
      ..lineTo(104, 52 + 2.5)
      ..quadraticBezierTo(104, 61 + 2.5, 95, 65 + 2.5)
      ..lineTo(48, 84 + 2.5)
      ..quadraticBezierTo(36, 89 + 2.5, 36, 76 + 2.5)
      ..close();
    canvas.drawPath(top, paint);
    canvas.drawPath(bottom, paint);
  }

  @override
  bool shouldRepaint(_MarkPainter oldDelegate) => false;
}
