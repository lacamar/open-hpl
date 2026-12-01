#include "impl/GLSLShader.h"

namespace hpl {

	cGLSLShader::~cGLSLShader()
	{
		ohpl_glsh_free(mlRs);
	}

}
